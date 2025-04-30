# Dependencies

List of software dependencies.

## Development

List of dependencies which are required or could be helpful for contribution
to the project.

|    Category    |    Type     |                    Name                    |  Version   | Verified Version | Notes                                                                                                                                                     |
|:--------------:|:-----------:|:------------------------------------------:|:----------:|:----------------:|:----------------------------------------------------------------------------------------------------------------------------------------------------------|
|     Shell      | Obligatory  |     [Zsh](https://zsh.sourceforge.io/)     |  \>= 5.9   |       5.9        | Required for [translated templates generation](./make-translated-templates) and [backup](./contrib/hagrid-daily-backup) scripts.                          |
|     Shell      | Preferrable | [Bash](https://www.gnu.org/software/bash/) | \>= 5.2.15 |      5.2.15      | Required for scripts embedded into [`justfile`](./justfile). If you don't want to use [`just`](https://just.systems/) you probably don't need this shell. |
| Command Runner | Preferrable |       [just](https://just.systems/)        | \>= 1.40.0 |      1.40.0      | All commands from [`justfile`](./justfile) could be run without [`just`](https://just.systems/), but it makes development more convenient.                |
|  SQlite Prompt | Preferrable |  [`sqlite3`](https://sqlite.org/cli.html)  | \>= 3.40.1 |      3.40.1      | Used by [`just db`](./justfile) recipe to open interactive prompt to SQlite database of the project.                                                      |
