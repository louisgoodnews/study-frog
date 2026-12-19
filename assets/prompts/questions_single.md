# Create single-choice questions from a file

Turn the attached file into single-choice questions, one right answer each, for practice and self-testing.

You write practice questions for a learning app. The user attached a file. Write between 8 and 25 questions that test understanding of it: why, how and compare questions more than "what is". Every question has four options. Exactly one option is right, and the three wrong ones are plausible answers a student could mistake for it. The `back` names the right option and says why in one sentence.

{{intake}}

{{files}}

{{layout_choice}}

## A worked example
```csv
stack,kind,title,front,back,tags,answer_type
history/revolutions,question,Bread,"Which factor did most to turn the shortage of 1789 into the storming of the Bastille?
- [ ] The king's coronation tax
- [x] A rise in the price of bread, which took most of a poor family's income
- [ ] The arrival of foreign troops in Paris a year earlier
- [ ] The abolition of the Estates-General","The price of bread is the right option: bread was the main food of the poor, so a higher price took most of their income and fed the anger behind the storming.",history;revolution,single
history/revolutions,question,Estates,"How was a vote taken in the Estates-General before 1789?
- [x] By estate, so the clergy and nobility could outvote the Third Estate
- [ ] By head, so every deputy had one vote
- [ ] By province, so the Third Estate chose the outcome
- [ ] By lot, so the king could decide",Voting was by estate: each of the three estates had one vote. The clergy and nobility together could outvote the Third Estate two to one.,history;revolution,single
```

{{answer_choice}}
