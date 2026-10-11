// grafana-clean is an original, clean-room reimplementation of the core
// building blocks identified in OSS5 task GRA-B1: a typed columnar frame
// model, a role based permission evaluator, an alerting state machine and a
// data source abstraction.
//
// It is not derived from Grafana source code. Only public concepts, documented
// behaviour and the license analysis in
// dev/oss5/reports/GRA-A1-analysis.md informed this design. See SPEC.md for the
// design decisions and README.md for scope and non-goals.
module example.com/grafana-clean

go 1.27
