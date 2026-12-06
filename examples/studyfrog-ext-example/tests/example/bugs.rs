//! Regression tests for the benchmark exports that broke the importer (BUG-0011 and BUG-0014).

use studyfrog_ext_example::csv::import_csv;
use studyfrog_ext_example::tsv::import_tsv;

#[test]
fn bug_0011_benchmark_csv_and_prompt_header() {
    let csv = "stack,kind,title,front,back,tags\n\
        psychologie/multivariate-verfahren,card,,Welche Variable wird in Regressionsanalysen als Regressand bezeichnet?,Die abhängige Variable Y.,Regression;Grundbegriffe\n\
        psychologie/multivariate-verfahren,card,,Wie lautet die Gleichung einer zweifachen linearen Regression für die Zufallsvariablen X, Y und Z?,E(Y|X, Z) = beta_0 + beta_1 * X + beta_2 * Z.,Multiple_Regression;Zweifache_Regression\n\
        psychologie/multivariate-verfahren,card,,Was versteht man unter dem Begriff multiple Determiniertheit im Kontext von Regressionen?,Dass eine Variable in der Realität fast nie nur von einer einzigen, sondern von mehreren (meist unbekannten) anderen Variablen beeinflusst wird.,Multiple_Regression;Grundbegriffe\n";
    let cards = import_csv(csv).unwrap();
    assert_eq!(cards.len(), 3);
    assert_eq!(
        cards[0].front,
        "Welche Variable wird in Regressionsanalysen als Regressand bezeichnet?"
    );
    assert_eq!(cards[0].back, "Die abhängige Variable Y.");
    assert_eq!(cards[0].title, "");
    assert_eq!(cards[0].tags, ["Regression", "Grundbegriffe"]);
    assert_eq!(
        cards[1].front,
        "Wie lautet die Gleichung einer zweifachen linearen Regression für die Zufallsvariablen X, Y und Z?"
    );
    assert_eq!(
        cards[1].back,
        "E(Y|X, Z) = beta_0 + beta_1 * X + beta_2 * Z."
    );
    assert_eq!(
        cards[1].tags,
        ["Multiple_Regression", "Zweifache_Regression"]
    );
    assert_eq!(
        cards[2].back,
        "Dass eine Variable in der Realität fast nie nur von einer einzigen, sondern von mehreren (meist unbekannten) anderen Variablen beeinflusst wird."
    );
    assert_eq!(cards[2].tags, ["Multiple_Regression", "Grundbegriffe"]);
}

#[test]
fn bug_0014_unquoted_multiline_and_comma_csv_import() {
    let csv = "stack,kind,title,front,back,tags\n\
        psychologische-diagnostik,card,,Who is the lecturer for the module 'Psychologische Diagnostik und Evaluation'?,Prof. Dr. Christian Kandler,organisation\n\
        psychologische-diagnostik,card,,What is the office address of Prof. Dr. Christian Kandler?,An der Morgenbreede 39, 33615 Bielefeld, Raum H1-115a,organisation\n\
        psychologische-diagnostik,card,,What are the four main reasons why we need accurate psychological diagnostics?,1. Accurate description of human experience and behavior\n\
2. Testing psychological theories explaining human experience and behavior\n\
3. Psychologically grounded prediction and decision making\n\
4. Evaluation of predictions and psychological measures,objectives\n\
        psychologische-diagnostik,card,,What are the three main perspectives of psychological diagnostics mentioned in the slides?,Idiographic, Nomothetic, and Differential,perspectives\n";
    let cards = import_tsv(csv).unwrap();
    assert_eq!(cards.len(), 4);
    assert_eq!(
        cards[1].back,
        "An der Morgenbreede 39, 33615 Bielefeld, Raum H1-115a"
    );
    assert_eq!(cards[1].tags, ["organisation"]);
    assert_eq!(
        cards[2].front,
        "What are the four main reasons why we need accurate psychological diagnostics?"
    );
    assert_eq!(
        cards[2].back,
        "1. Accurate description of human experience and behavior\n\
2. Testing psychological theories explaining human experience and behavior\n\
3. Psychologically grounded prediction and decision making\n\
4. Evaluation of predictions and psychological measures"
    );
    assert_eq!(cards[2].tags, ["objectives"]);
    assert_eq!(cards[3].back, "Idiographic, Nomothetic, and Differential");
    assert_eq!(cards[3].tags, ["perspectives"]);
}
