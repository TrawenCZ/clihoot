use serde::{Deserialize, Serialize};

use crate::components::screens::question_configure::QuestionKindPure;

use super::question_list::QuestionList;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct QuestionConfigureStruct {
    pub question_list: QuestionList,
    pub curr_question_index: usize,
    pub default_question_type: QuestionKindPure,
}
