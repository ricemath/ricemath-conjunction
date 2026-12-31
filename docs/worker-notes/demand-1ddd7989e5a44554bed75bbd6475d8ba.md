I will repair the reported Python number-form typing findings without changing dispatch behavior.
I will inspect the package rules and the current implementation, then make narrow typing corrections.
I will run focused Python tests and applicable lint checks; the full gate is reserved for the factory.
The indexed forms and C ratio header are present. The first pyright run reproduced the findings; explicit narrowing removes most and exposes a dataclass class-versus-instance case to finish.
Pyright now reports zero errors on both reported files, and the focused number-form, parity, and fixture replay tests are running. Refurb and the required repository lint commands are being checked next.
