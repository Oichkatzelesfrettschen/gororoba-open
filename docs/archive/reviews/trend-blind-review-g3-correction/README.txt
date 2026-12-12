Review record: docs: correct the G3 disposition of the trend-blind review record (gororoba-open pull request 347)

Scope. Row G3 of associator-trend-blind-family-controls/reconciliation.txt called a reader's W5
interval, 0.00050800 to 0.00099432, unverified. That interval is the daily_file interval of W5 at
line 26 of experiments/identifiability/associator_trend_blind_family_results.toml, whose header
gives the arm order daily_file / frozen_training / prewindow_rolling. G3 moves to "checked without
change", the reader paragraph names the source line, and the tally in reconciliation.txt and
README.txt reads 19 fixed, 8 boundary, 1 refuted, 2 checked without change.

Review. Tier T1 (two text files, 8 changed lines). The Gemini 4 Neon low pass returned HTTP 429
(quota), so agy on claude-sonnet-5-5-high read 7d938c47 in its place, under the owner's fallback
ruling for an unavailable Neon. It confirmed the four claims (the daily_file interval, the
frozen_training lower end 0.00025178, the 30-row recount, ASCII and no private fact) and raised two
low notes: a chronology sentence in the tally line, removed in ec979e94, and the cited
window/summary.json line, which lies outside the repository and leaves the edit's wording accurate.
The Advisor read ec979e94 last and asked for the arm order to be read from the results file header,
which confirms it. The hosted Codex round on ec979e94 found no issues, and CI passed.
