pub trait FormElement {
    // return the label and value of the form element
    fn get_label_value_pair(&self) -> (String, String);
    fn get_value(&self) -> Option<String>;
}
