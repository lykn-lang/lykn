# Why rebuild together?

Duncan clarified that there is no deployed 0.5.0 population to support.
Two controls built today can answer the programming language question.
Can a library still read a choice list and use its contents if it loses
the ability to replace the list on its containing case? The real
filesystem macros answered yes. The array reference survived.

Keep three decisions separate. The interface schema tells a reader
which type facts it can use. The producer decides how it constructs
values. A clean build decides which files actually execute. The trial
let us vary those independently and exposed a missing build step.
Keeping an unused static import also retained much more code than
changing the producer cost in the measured program.

Use a clean ordinary build as the next acceptance test. Rebuild every
affected companion and dependency, then run the existing consumers
without hand-replacing any products. Keep a deliberately stale transitive
product as a control. There is no need to maintain two package lines.
