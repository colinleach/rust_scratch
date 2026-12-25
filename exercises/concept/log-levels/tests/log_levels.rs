use log_levels::*;

#[test]
fn task_1_level_info() {
    assert_eq!(log_level("[INFO]: Timezone changed"), "INFO");
}

#[test]
#[ignore]
fn task_1_level_warning() {
    assert_eq!(log_level("[WARNING]: Disk almost full"), "WARNING");
}

#[test]
#[ignore]
fn task_1_level_error() {
    assert_eq!(log_level("[ERROR]: Disk full"), "ERROR");
}

#[test]
#[ignore]
fn task_1_level_when_the_message_names_another() {
    assert_eq!(
        log_level("[ERROR]: No INFO after the last [WARNING]"),
        "ERROR"
    );
}

#[test]
#[ignore]
fn task_2_message_info() {
    assert_eq!(message("[INFO]: Timezone changed"), "Timezone changed");
}

#[test]
#[ignore]
fn task_2_message_warning() {
    assert_eq!(message("[WARNING]: Disk almost full"), "Disk almost full");
}

#[test]
#[ignore]
fn task_2_message_error() {
    assert_eq!(message("[ERROR]: Disk full"), "Disk full");
}

#[test]
#[ignore]
fn task_2_message_with_spaces_around_it() {
    assert_eq!(
        message("[WARNING]:   Timezone not set  \r\n"),
        "Timezone not set"
    );
}

#[test]
#[ignore]
fn task_2_message_with_colons_and_brackets() {
    assert_eq!(
        message("[ERROR]: Bad time: [ERROR]: 12:61"),
        "Bad time: [ERROR]: 12:61"
    );
}

#[test]
#[ignore]
fn task_3_reformat_info() {
    assert_eq!(
        reformat("[INFO]: Operation completed"),
        "Operation completed (info)"
    );
}

#[test]
#[ignore]
fn task_3_reformat_warning() {
    assert_eq!(
        reformat("[WARNING]: Decreased performance"),
        "Decreased performance (warning)"
    );
}

#[test]
#[ignore]
fn task_3_reformat_error() {
    assert_eq!(
        reformat("[ERROR]:  Disk defragmented  "),
        "Disk defragmented (error)"
    );
}

#[test]
#[ignore]
fn task_4_short_format_info() {
    assert_eq!(
        short_format("[INFO]: Operation completed"),
        "1:Operation completed"
    );
}

#[test]
#[ignore]
fn task_4_short_format_warning() {
    assert_eq!(
        short_format("[WARNING]: Disk almost full"),
        "2:Disk almost full"
    );
}

#[test]
#[ignore]
fn task_4_short_format_error() {
    assert_eq!(
        short_format("[ERROR]: Invalid operation"),
        "3:Invalid operation"
    );
}
