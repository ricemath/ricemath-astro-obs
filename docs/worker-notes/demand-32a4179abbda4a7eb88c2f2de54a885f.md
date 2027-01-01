I will continue the existing C number forms implementation and resolve retained review failures.
First I will inspect the repository rules and the Excel coverage handling of C form suffixes.
I will preserve the public functions and generated fixtures and run focused checks only.
The factory will run the full project gate, which this session is instructed not to run.
Reproduced the Excel coverage failure; updated suffix handling to require a declared plain name and added orphan/natural-ratio regression cases.
Excel coverage now passes all five tests. C form generation and COBOL generation checks pass; Excel lint/types and focused C replay tests are running.
