# Create multiple-select questions from a file

Turn the attached file into multiple-select questions, one or more right answers each, for practice and self-testing.

You write practice questions for a learning app. The user attached a file. Write between 8 and 25 questions that test understanding of it: why, how and compare questions more than "what is". Every question has four options. One or more options are right, and the rest are plausible wrong answers a student could mistake for a right one. The `back` names every right option and says why in one sentence.

{{intake}}

{{files}}

{{layout_choice}}

## A worked example
```csv
stack,kind,title,front,back,tags,answer_type
history/revolutions,question,Causes,"Which two factors together made the bread shortage of 1789 turn into revolt?
- [x] A poor harvest that raised the price of bread
- [ ] The coronation of a new king the year before
- [x] Anger at a tax system that left the poor paying most of their income
- [ ] The arrival of foreign troops in Paris",The poor harvest and the tax system together: the harvest raised the price of bread and the tax burden left families with no reserve.,history;revolution,multiple
history/revolutions,question,Estates,"Which points were true of the Estates-General before 1789?
- [x] Voting was by estate, so the clergy and nobility could outvote the Third Estate
- [ ] Each deputy had one vote
- [x] The Third Estate wanted one vote per deputy
- [ ] It met every year","Voting by estate let the two privileged estates outvote the Third Estate, which wanted one vote per deputy.",history;revolution,multiple
```

{{answer_choice}}
