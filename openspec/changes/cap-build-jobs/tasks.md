# Tasks

- [x] 1.1 The repository builds with at most four jobs.
  Verify: `.cargo/config.toml` holds `jobs = 4`, and `cargo test --no-run`
  finishes with a peak commit under 40 GB, measured with the sampler described
  in the proposal.
- [x] 1.2 The reason is recorded where a reader will find it.
  Verify: `grep -n 'jobs' REPO-FACTS.md AGENTS.md` finds the measurement and the
  Project facts line.
- [x] 2.1 The gate is green with the cap.
  Verify: `bash scripts/verify.sh` exits 0.
