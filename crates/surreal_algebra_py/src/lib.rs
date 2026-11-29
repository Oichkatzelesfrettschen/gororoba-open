// SPDX-License-Identifier: GPL-2.0-or-later
//! Python module `surreal_algebra_py`: the `surreal_algebra` Hahn-series
//! type and its Cayley-Dickson valuation jump, exposed through PyO3.
//!
//! Rationals enter as `fractions.Fraction`, `int` or a `(numerator,
//! denominator)` pair of ints, and leave as `fractions.Fraction`. A float is
//! rejected, since it carries no exact rational. Numerators and denominators
//! must fit in `i128`; an operation whose intermediate value leaves that
//! domain raises `OverflowError`.
//!
//! `valuation_jump` returns `("finite", q)`, `("at_least", q)` or
//! `("infinite",)`, the three cases of `surreal_algebra::Valuation`.

mod convert;

use std::panic::{AssertUnwindSafe, catch_unwind};

use pyo3::exceptions::{PyOverflowError, PyTypeError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::PyTuple;
use surreal_algebra::{HahnSeries, Q};

use convert::{ConvError, check_dim, ratio, tag};

fn conv_err(e: ConvError) -> PyErr {
    match e {
        ConvError::OutOfRange => PyOverflowError::new_err(e.to_string()),
        _ => PyValueError::new_err(e.to_string()),
    }
}

/// Runs `f`, mapping the i128-overflow panic of the Rust crate to
/// `OverflowError`.
fn guarded<T>(f: impl FnOnce() -> T) -> PyResult<T> {
    catch_unwind(AssertUnwindSafe(f))
        .map_err(|_| PyOverflowError::new_err("rational arithmetic left the i128 domain"))
}

fn q_from_py(obj: &Bound<'_, PyAny>) -> PyResult<Q> {
    if let Ok((n, d)) = obj.extract::<(i128, i128)>() {
        return ratio(n, d).map_err(conv_err);
    }
    let bad =
        || PyTypeError::new_err("expected Fraction, int or a (numerator, denominator) int pair");
    let n = obj.getattr("numerator").map_err(|_| bad())?;
    let d = obj.getattr("denominator").map_err(|_| bad())?;
    ratio(n.extract()?, d.extract()?).map_err(conv_err)
}

fn q_to_py<'py>(py: Python<'py>, q: &Q) -> PyResult<Bound<'py, PyAny>> {
    py.import("fractions")?
        .getattr("Fraction")?
        .call1((*q.numer(), *q.denom()))
}

fn series_list(xs: &[PyRef<'_, PyHahnSeries>]) -> Vec<HahnSeries> {
    xs.iter().map(|s| s.inner.clone()).collect()
}

/// A truncated Hahn series: finitely many terms c t^q modulo O(t^precision).
#[pyclass(
    name = "HahnSeries",
    module = "surreal_algebra_py",
    frozen,
    eq,
    skip_from_py_object
)]
#[derive(Debug, PartialEq, Eq)]
struct PyHahnSeries {
    inner: HahnSeries,
}

#[pymethods]
impl PyHahnSeries {
    /// `HahnSeries(terms, precision=None)` from (exponent, coefficient)
    /// pairs; equal exponents add and terms at or above `precision` drop.
    #[new]
    #[pyo3(signature = (terms, precision=None))]
    fn new(terms: &Bound<'_, PyAny>, precision: Option<&Bound<'_, PyAny>>) -> PyResult<Self> {
        let mut pairs = Vec::new();
        for item in terms.try_iter()? {
            let (exp, coeff) = item?.extract::<(Bound<'_, PyAny>, Bound<'_, PyAny>)>()?;
            pairs.push((q_from_py(&exp)?, q_from_py(&coeff)?));
        }
        let precision = precision.map(q_from_py).transpose()?;
        let inner = guarded(|| HahnSeries::from_terms(pairs, precision))?;
        Ok(Self { inner })
    }

    /// Lowest retained exponent, or `None` when no term is retained.
    fn valuation<'py>(&self, py: Python<'py>) -> PyResult<Option<Bound<'py, PyAny>>> {
        self.inner.valuation().map(|q| q_to_py(py, &q)).transpose()
    }

    /// Coefficient of the lowest-exponent term, or `None` for zero.
    fn leading_coeff<'py>(&self, py: Python<'py>) -> PyResult<Option<Bound<'py, PyAny>>> {
        self.inner
            .leading_coeff()
            .map(|q| q_to_py(py, &q))
            .transpose()
    }

    /// Truncation order, or `None` for an exact series.
    fn precision<'py>(&self, py: Python<'py>) -> PyResult<Option<Bound<'py, PyAny>>> {
        self.inner.precision().map(|q| q_to_py(py, &q)).transpose()
    }

    /// Coefficient of t^exp.
    fn coeff<'py>(&self, py: Python<'py>, exp: &Bound<'py, PyAny>) -> PyResult<Bound<'py, PyAny>> {
        q_to_py(py, &self.inner.coeff(q_from_py(exp)?))
    }

    /// Terms as (exponent, coefficient) pairs in increasing exponent order.
    fn terms<'py>(&self, py: Python<'py>) -> PyResult<Vec<Bound<'py, PyTuple>>> {
        self.inner
            .terms()
            .map(|(e, c)| PyTuple::new(py, [q_to_py(py, &e)?, q_to_py(py, &c)?]))
            .collect()
    }

    /// True when no term lies below the precision.
    fn is_zero(&self) -> bool {
        self.inner.is_zero()
    }

    /// The series known only modulo O(t^precision) at the lower order.
    fn truncated(&self, precision: &Bound<'_, PyAny>) -> PyResult<Self> {
        let n = q_from_py(precision)?;
        Ok(Self {
            inner: guarded(|| self.inner.truncated(n))?,
        })
    }

    fn __add__(&self, other: PyRef<'_, Self>) -> PyResult<Self> {
        Ok(Self {
            inner: guarded(|| &self.inner + &other.inner)?,
        })
    }

    fn __sub__(&self, other: PyRef<'_, Self>) -> PyResult<Self> {
        Ok(Self {
            inner: guarded(|| &self.inner - &other.inner)?,
        })
    }

    fn __mul__(&self, other: PyRef<'_, Self>) -> PyResult<Self> {
        Ok(Self {
            inner: guarded(|| &self.inner * &other.inner)?,
        })
    }

    fn __neg__(&self) -> PyResult<Self> {
        Ok(Self {
            inner: guarded(|| -&self.inner)?,
        })
    }

    fn __repr__(&self) -> String {
        let terms: Vec<String> = self
            .inner
            .terms()
            .map(|(e, c)| format!("({e}, {c})"))
            .collect();
        match self.inner.precision() {
            Some(p) => format!("HahnSeries([{}], precision={p})", terms.join(", ")),
            None => format!("HahnSeries([{}])", terms.join(", ")),
        }
    }
}

/// Cayley-Dickson product of two coordinate lists of dimension `dim`.
#[pyfunction]
#[pyo3(name = "hahn_cd_multiply")]
fn py_hahn_cd_multiply(
    dim: usize,
    xs: Vec<PyRef<'_, PyHahnSeries>>,
    ys: Vec<PyRef<'_, PyHahnSeries>>,
) -> PyResult<Vec<PyHahnSeries>> {
    check_dim(dim, xs.len(), ys.len()).map_err(conv_err)?;
    let (x, y) = (series_list(&xs), series_list(&ys));
    let prod = guarded(|| surreal_algebra::hahn_cd_multiply(dim, &x, &y))?;
    Ok(prod
        .into_iter()
        .map(|inner| PyHahnSeries { inner })
        .collect())
}

/// Valuation jump tv(xy) - tv(x) - tv(y) as a tagged tuple.
#[pyfunction]
#[pyo3(name = "valuation_jump")]
fn py_valuation_jump<'py>(
    py: Python<'py>,
    dim: usize,
    xs: Vec<PyRef<'py, PyHahnSeries>>,
    ys: Vec<PyRef<'py, PyHahnSeries>>,
) -> PyResult<Bound<'py, PyTuple>> {
    check_dim(dim, xs.len(), ys.len()).map_err(conv_err)?;
    let (x, y) = (series_list(&xs), series_list(&ys));
    let jump = guarded(|| surreal_algebra::valuation_jump(dim, &x, &y))?;
    match tag(&jump) {
        (name, Some(q)) => PyTuple::new(py, [name.into_pyobject(py)?.into_any(), q_to_py(py, &q)?]),
        (name, None) => PyTuple::new(py, [name]),
    }
}

#[pymodule]
fn surreal_algebra_py(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<PyHahnSeries>()?;
    m.add_function(wrap_pyfunction!(py_hahn_cd_multiply, m)?)?;
    m.add_function(wrap_pyfunction!(py_valuation_jump, m)?)?;
    Ok(())
}
