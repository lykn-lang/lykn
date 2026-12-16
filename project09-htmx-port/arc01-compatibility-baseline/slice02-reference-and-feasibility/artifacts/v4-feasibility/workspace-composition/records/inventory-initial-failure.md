The first attempt to write inventory files used `../records/...` while the
command cwd was the candidate root, so shell redirection reported that the
parent-level records paths did not exist. It created no inventory outputs and
changed no source or generated files. The later command used `records/...` and
completed successfully. The original tool response was partially truncated;
those visible shell errors were not retained as a full stdout/stderr triplet.
