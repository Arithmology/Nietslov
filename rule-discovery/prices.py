"""Price sensitivity on the original training outcomes. No holdout observations used."""
from train import choose,load,save
rows=load('train-results.json')
prices=[]
for i,row in enumerate(rows):
    if all(r['ok'] for r in row['results']):
        reads=sum(r['probes'] for r in row['results'])
        questions=sum(r['judgments'] for r in row['results'])
        prices.append(dict(index=i,program=row['program'],reads=reads,teacher_calls=questions,
                           equal=reads+questions,expensive=reads+25*questions))
for r in rows:
    for case in r['results']:case['judgments']*=25
winner=choose(rows,'price25')
save('prices.json',{'alternatives':prices,'at_one':load('training.json'),'at_25':winner})
print(winner)
