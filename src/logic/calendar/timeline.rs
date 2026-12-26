//! Timeline geometry, task lane layout, and month-cell capacity math.

use chrono::Timelike;

use crate::logic::workspace_data::Task;

pub const TIMELINE_HOUR_HEIGHT: f32 = 60.0;
pub const TIMELINE_BLOCK_HEIGHT: f32 = 30.0;
pub const TIMELINE_HEIGHT: f32 = 24.0 * TIMELINE_HOUR_HEIGHT;
pub const TIMELINE_BLOCK_MINUTES: i32 = 30;
const TIMELINE_SNAP_MINUTES: i32 = 30;
const MAX_TIMED_MINUTES: i32 = 23 * 60 + 59;
const MAX_SNAPPED_MINUTES: i32 = 23 * 60 + 30;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TimelineTask<'a> {
    pub task: &'a Task,
    pub minutes: i32,
    pub lane: usize,
    pub lanes: usize,
}

/// Parses a stored `HH:MM` value into minutes since midnight (clamped to 23:59).
pub fn parse_timeline_time(time: Option<&str>) -> Option<i32> {
    let time = time?.trim();
    if time.is_empty() {
        return None;
    }
    let (hours_part, minutes_part) = time.split_once(':').unwrap_or((time, "0"));
    let hours = hours_part.parse::<i32>().ok()?;
    let minutes = minutes_part.parse::<i32>().unwrap_or(0);
    if !hours_part.chars().all(|ch| ch.is_ascii_digit())
        || !minutes_part.chars().all(|ch| ch.is_ascii_digit())
    {
        return None;
    }
    Some((hours * 60 + minutes).clamp(0, MAX_TIMED_MINUTES))
}

pub fn snap_timeline_minutes(minutes: f32) -> i32 {
    let snapped = (minutes / TIMELINE_SNAP_MINUTES as f32).round() as i32 * TIMELINE_SNAP_MINUTES;
    snapped.clamp(0, MAX_SNAPPED_MINUTES)
}

pub fn format_timeline_time(minutes: i32) -> String {
    format!("{:02}:{:02}", minutes / 60, minutes % 60)
}

pub fn timeline_time_from_height(y: f32, height: f32) -> String {
    let ratio = (y / height.max(1.0)).clamp(0.0, 0.999);
    format_timeline_time(snap_timeline_minutes(ratio * 24.0 * 60.0))
}

pub fn timeline_time_from_y(y: f32) -> String {
    timeline_time_from_height(y, TIMELINE_HEIGHT)
}

/// Groups overlapping 30-minute task blocks into clusters and assigns lanes.
pub fn layout_timeline_tasks(tasks: &[Task]) -> Vec<TimelineTask<'_>> {
    let refs: Vec<&Task> = tasks.iter().collect();
    layout_timeline_refs(&refs)
}

/// Sorts calendar tasks by due time, then case-insensitive title, without allocating in the comparator.
pub fn sort_calendar_tasks(tasks: &mut Vec<&Task>) {
    tasks.sort_by(|a, b| {
        a.due_time
            .as_deref()
            .unwrap_or("")
            .cmp(b.due_time.as_deref().unwrap_or(""))
            .then_with(|| compare_titles_ci(&a.title, &b.title))
    });
}

/// Case-insensitive code-point comparison matching `a.to_lowercase().cmp(&b.to_lowercase())`
/// without allocating a lowercased copy per task.
fn compare_titles_ci(a: &str, b: &str) -> std::cmp::Ordering {
    let mut left = a.chars().flat_map(char::to_lowercase);
    let mut right = b.chars().flat_map(char::to_lowercase);
    loop {
        match (left.next(), right.next()) {
            (Some(x), Some(y)) if x == y => {}
            (Some(x), Some(y)) => return x.cmp(&y),
            (None, Some(_)) => return std::cmp::Ordering::Less,
            (Some(_), None) => return std::cmp::Ordering::Greater,
            (None, None) => return std::cmp::Ordering::Equal,
        }
    }
}

pub fn layout_timeline_refs<'a>(tasks: &[&'a Task]) -> Vec<TimelineTask<'a>> {
    let mut timed: Vec<(&'a Task, i32)> = tasks
        .iter()
        .filter_map(|task| {
            parse_timeline_time(task.due_time.as_deref()).map(|minutes| (*task, minutes))
        })
        .collect();
    timed.sort_by(|a, b| {
        a.1.cmp(&b.1)
            .then_with(|| compare_titles_ci(&a.0.title, &b.0.title))
    });

    let mut result: Vec<TimelineTask<'_>> = Vec::with_capacity(timed.len());
    let mut cluster: Vec<(&Task, i32, usize)> = Vec::new();
    let mut lane_ends: Vec<i32> = Vec::new();
    let mut cluster_end: i32 = -1;

    for (task, start) in timed {
        let end = start + TIMELINE_BLOCK_MINUTES;
        if !cluster.is_empty() && start >= cluster_end {
            flush_cluster(&mut cluster, &mut lane_ends, &mut result);
        }
        let lane = match lane_ends.iter().position(|&lane_end| lane_end <= start) {
            Some(index) => {
                lane_ends[index] = end;
                index
            }
            None => {
                lane_ends.push(end);
                lane_ends.len() - 1
            }
        };
        cluster_end = cluster_end.max(end);
        cluster.push((task, start, lane));
    }
    flush_cluster(&mut cluster, &mut lane_ends, &mut result);
    result
}

fn flush_cluster<'a>(
    cluster: &mut Vec<(&'a Task, i32, usize)>,
    lane_ends: &mut Vec<i32>,
    result: &mut Vec<TimelineTask<'a>>,
) {
    if cluster.is_empty() {
        return;
    }
    let lanes = lane_ends.len().max(1);
    result.extend(cluster.drain(..).map(|(task, minutes, lane)| TimelineTask {
        task,
        minutes,
        lane,
        lanes,
    }));
    lane_ends.clear();
}

/// Default scroll focus: 08:00, or earlier when a timed task starts earlier.
pub fn focus_minutes<T: std::borrow::Borrow<Task>>(
    tasks: &[T],
    visible_keys: &[String],
    today: &str,
    now_minutes: Option<i32>,
) -> i32 {
    focus_minutes_iter(
        tasks.iter().map(|task| task.borrow()),
        visible_keys,
        today,
        now_minutes,
    )
}

/// Scoped variant of [`focus_minutes`] for callers holding the full task list:
/// filters with `in_scope` so no scoped task vector needs to be materialised.
pub fn focus_minutes_scoped(
    tasks: &[Task],
    in_scope: impl Fn(&Task) -> bool,
    visible_keys: &[String],
    today: &str,
    now_minutes: Option<i32>,
) -> i32 {
    focus_minutes_iter(
        tasks.iter().filter(|task| in_scope(task)),
        visible_keys,
        today,
        now_minutes,
    )
}

fn focus_minutes_iter<'a>(
    tasks: impl Iterator<Item = &'a Task>,
    visible_keys: &[String],
    today: &str,
    now_minutes: Option<i32>,
) -> i32 {
    let mut earliest: Option<i32> = None;
    for task in tasks {
        let Some(date) = task.due_date.as_deref() else {
            continue;
        };
        if !visible_keys.iter().any(|key| key == date) {
            continue;
        }
        if let Some(minutes) = parse_timeline_time(task.due_time.as_deref()) {
            earliest = Some(earliest.map_or(minutes, |current| current.min(minutes)));
        }
    }
    if let Some(minutes) = earliest {
        return minutes.min(8 * 60);
    }
    if visible_keys.iter().any(|key| key == today)
        && let Some(now) = now_minutes
    {
        return now;
    }
    8 * 60
}

pub fn timeline_scroll_top(focus: i32) -> f32 {
    ((focus as f32 / 60.0) - 2.0).max(0.0) * TIMELINE_HOUR_HEIGHT
}

/// Height of the month cell's "+N more" row, shared with the month view.
pub const MONTH_MORE_HEIGHT: f32 = 18.0;
/// Fixed height of the month view weekday header row.
pub const MONTH_WEEKDAY_HEADER_HEIGHT: f32 = 27.0;
/// Bottom padding inside a month day cell. Kept compact so the extra space can
/// hold another task chip before falling back to the "+N more" row.
pub const MONTH_CELL_PADDING_BOTTOM: f32 = 3.0;
/// Minimum month cell height enforced even when the viewport is smaller.
pub const MONTH_MIN_ROW_HEIGHT: f32 = 104.0;
const MONTH_VIEW_PADDING_TOP: f32 = 8.0;
const MONTH_VIEW_PADDING_BOTTOM: f32 = 12.0;

/// Computes the month grid row height from the height available to the
/// calendar body (after the custom title bar, outer card chrome, and calendar
/// header). The card must fit inside the body padding so the month view does
/// not gain a vertical scrollbar on normal-sized windows.
pub fn month_row_height(body_height: f32, row_count: usize) -> f32 {
    let row_count = row_count.max(1) as f32;
    let grid_inside = body_height - MONTH_VIEW_PADDING_TOP - MONTH_VIEW_PADDING_BOTTOM - 2.0;
    let rows_height = grid_inside - (MONTH_WEEKDAY_HEADER_HEIGHT + 1.0) - (row_count - 1.0);
    (rows_height / row_count).max(MONTH_MIN_ROW_HEIGHT)
}

/// Month cell capacity from the desktop layout: 6 px cell padding top, 3 px
/// bottom, 20 px date header, 4 px header gap, 20 px chips with 2 px gaps, and
/// an 18 px "+N more" row.
pub fn month_task_limits(cell_height: f32) -> (usize, usize) {
    const FIXED_HEIGHT: f32 = 33.0;
    const CHIP_STRIDE: f32 = 22.0;
    const CHIP_GAP: f32 = 2.0;
    // Fractional row heights can leave a sub-pixel shortfall; let content use
    // up to 1 px of the 6 px bottom padding instead of dropping a whole chip.
    const TOLERANCE: f32 = 1.0;
    let available = cell_height - FIXED_HEIGHT;
    let without_more = ((available + CHIP_GAP + TOLERANCE) / CHIP_STRIDE)
        .floor()
        .max(0.0) as usize;
    let with_more = ((available - MONTH_MORE_HEIGHT + TOLERANCE) / CHIP_STRIDE)
        .floor()
        .max(0.0) as usize;
    (without_more, with_more)
}

pub fn now_minutes_local() -> i32 {
    let now = chrono::Local::now().time();
    now.hour() as i32 * 60 + now.minute() as i32
}
