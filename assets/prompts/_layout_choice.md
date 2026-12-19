## The layout of your answer
Answer with a CSV file: comma-separated text, one row per item, UTF-8 without a byte order mark, one line break between rows, no blank lines. The first line is one comment that names you: `# ` followed by your model name and version. The next row is the header:

stack,kind,title,front,back,tags,answer_type

Every row is a question, with `kind` set to `question`. The seven columns are the six of the standard layout plus `answer_type`:

| Column | What it holds | Required |
|---|---|---|
| stack | The folder of the stack the item goes into, such as `biology` or `biology/cells`: lower case words, `/` between levels, no leading `/`, no `..`. Repeat it on every row. | yes |
| kind | Exactly `question`. | yes |
| title | A short name. May be empty. | no |
| front | The question on the first line or lines, then one line per option. A wrong option starts with `- [ ] `, a right option with `- [x] `. Nothing comes after the last option. | yes |
| back | The answer: name the right option or options in words, and say why in one sentence. | yes |
| tags | Tags separated by semicolons, such as `exam;chapter-3`. May be empty. | no |
| answer_type | Exactly `single` when one option is right, or `multiple` when two or more are right. | yes |

How to write the cells:
- Put a cell in double quotes when it contains a comma, a double quote or a line break. The options of `front` are on separate lines, so `front` is always in double quotes.
- Write a double quote inside a quoted cell as two double quotes (`""`).
- Every row has exactly seven cells, so a row with an empty `title` and `tags` still has its commas.
- Never leave `front` empty, and never leave `back` empty.
