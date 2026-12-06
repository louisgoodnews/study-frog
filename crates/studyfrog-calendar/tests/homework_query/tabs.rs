//! The quick-filter tabs of the planner show the expected items.

use studyfrog_calendar::homework::HomeworkStatus;
use studyfrog_calendar::homework_query::{HomeworkTab, planner_order, tab_filter};
use studyfrog_core::uid::Uid;

use super::{at, hw};

#[test]
fn tabs_show_the_expected_items() {
    let now = at(10, 12);
    let items = [
        hw(1, at(10, 18), HomeworkStatus::NotStarted, None),
        hw(2, at(9, 9), HomeworkStatus::InProgress, None),
        hw(3, at(12, 9), HomeworkStatus::Completed, None),
        hw(4, at(20, 9), HomeworkStatus::NotStarted, None),
    ];
    let ids = |tab| -> Vec<u128> {
        planner_order(&items, &tab_filter(tab, None), now)
            .iter()
            .map(|i| i.id.0)
            .collect()
    };
    assert_eq!(ids(HomeworkTab::All).len(), 4);
    assert_eq!(ids(HomeworkTab::Active), vec![2, 1, 4]);
    assert_eq!(ids(HomeworkTab::DueToday), vec![1]);
    assert_eq!(ids(HomeworkTab::Overdue), vec![2]);
    assert_eq!(ids(HomeworkTab::Completed), vec![3]);
    let course_only = tab_filter(HomeworkTab::Active, Some(Uid(9)));
    assert!(planner_order(&items, &course_only, now).is_empty());
    assert_eq!(HomeworkTab::default(), HomeworkTab::All);
}
