use crate::structs::question_list::{
    QuestionList, QuestionType, QuizQuestion, TrueOrFalseQuestion,
};

#[allow(dead_code)]
fn example() {
    // this is just example how the API works, for now...
    let my_question_list = QuestionList::new()
        .set_title("MY FIRST QUIZ")
        .unwrap()
        .add_question(QuestionType::Quiz(
            QuizQuestion::new()
                .set_question("What is the capital of France?")
                .unwrap()
                .set_time_to_answer(10)
                .unwrap()
                .add_answer("A", false)
                .unwrap()
                .add_answer("B", true)
                .unwrap()
                .add_answer("C", false)
                .unwrap()
                .add_answer("D", false)
                .unwrap()
                .clone(),
        ))
        .add_question(QuestionType::Quiz(
            QuizQuestion::new()
                .set_question("What is NOT the capital of Italy?")
                .unwrap()
                .set_time_to_answer(10)
                .unwrap()
                .add_answer("A", true)
                .unwrap()
                .add_answer("B", true)
                .unwrap()
                .add_answer("C", false)
                .unwrap()
                .add_answer("D", true)
                .unwrap()
                .clone(),
        ))
        .add_question(QuestionType::TrueFalse(
            TrueOrFalseQuestion::new()
                .set_question("Is the sky blue?")
                .unwrap()
                .set_correct_answer(true)
                .set_time_to_answer(10)
                .unwrap()
                .clone(),
        ))
        .clone();

    println!("my_question_list: {:?}", my_question_list);
    let serialized = serde_json::to_string_pretty(&my_question_list).unwrap();
    println!("serialized: {}", serialized);
    // deserialize a string into a struct
    let deserialized: QuestionList = serde_json::from_str(serialized.as_str()).unwrap();
    println!("deserialized: {:?}", deserialized);
}
