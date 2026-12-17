use super::*;
use crate::modules::completion::domain::test_fixtures::{comp, item, settings};
use crate::modules::completion::domain::value_objects::completion_result::CompletionResult;
use crate::modules::dropdown::domain::value_objects::key::Key;
use crate::modules::dropdown::domain::value_objects::key_code::KeyCode;
use crate::modules::dropdown::domain::value_objects::modifiers::Modifiers;
use crate::modules::specs::domain::value_objects::suggestion_kind::SuggestionKind;
use crate::modules::terminal_session::domain::entities::insertion_lock::INSERT_LOCK;
use crate::modules::terminal_session::domain::services::session_deadlines::REDRAW_GRACE;
use crate::modules::terminal_session::domain::services::session_deadlines::{
    EXIT_GRACE, FILE_POLL, RESIZE_DEBOUNCE, SPINNER_TICK,
};
use crate::modules::terminal_session::domain::value_objects::completion_query::CompletionQuery;
use crate::modules::terminal_session::domain::value_objects::key_route::KeyRoute;
use crate::modules::terminal_session::domain::value_objects::screen_state::ScreenStateParts;
use crate::modules::terminal_session::domain::value_objects::shell_event::ShellEvent;
use crate::modules::terminal_session::domain::value_objects::shell_marker::ShellMarker;

const SID: &str = "0123456789abcdef0123456789abcdef";

/// Arms one source of a deadline at the given instant.
type Arm = fn(&mut TerminalSession, Instant);

fn session_at(now: Instant) -> TerminalSession {
    let id = SessionId::new(SID.into()).unwrap();
    TerminalSession::new(TerminalSessionParts {
        id: id.clone(),
        launched_shell: Shell::Bash,
        settings: settings("{}"),
        tracker: MarkerTracker::new(id, Some(Shell::Bash), false),
        terminal_background: None,
        settings_modified: None,
        now,
    })
}

fn session() -> TerminalSession {
    session_at(Instant::now())
}

/// A session at a prompt (a command cycle is open), with the settings given as JSON.
fn session_at_prompt(json: &str) -> TerminalSession {
    let id = SessionId::new(SID.into()).unwrap();
    let mut tracker = MarkerTracker::new(id.clone(), Some(Shell::Bash), false);
    tracker.on_marker(ShellMarker::parse(&format!("NewCmd={SID}")), 0, 0);
    TerminalSession::new(TerminalSessionParts {
        id,
        launched_shell: Shell::Bash,
        settings: settings(json),
        tracker,
        terminal_background: None,
        settings_modified: None,
        now: Instant::now(),
    })
}

fn screen() -> ScreenState {
    ScreenState::plain(80, 24)
}

fn line(text: &str) -> Option<EditBuffer> {
    Some(EditBuffer::new(text.into(), text.len(), false, true))
}

#[test]
fn should_prefer_the_shell_the_tracker_saw_over_the_one_the_wrapper_launched() {
    let id = SessionId::new(SID.into()).unwrap();
    let session_with = |tracked: Option<Shell>| {
        TerminalSession::new(TerminalSessionParts {
            id: id.clone(),
            launched_shell: Shell::Zsh,
            settings: settings("{}"),
            tracker: MarkerTracker::new(id.clone(), tracked, false),
            terminal_background: None,
            settings_modified: None,
            now: Instant::now(),
        })
    };

    assert_eq!(
        (
            session_with(None).shell(),
            session_with(Some(Shell::Fish)).shell()
        ),
        (Shell::Zsh, Shell::Fish)
    );
}

#[test]
fn should_open_the_late_probe_window_until_a_cursor_report_closes_it() {
    let start = Instant::now();
    let mut session = session();
    session.expect_late_probe_reply(start);

    let inside = session.late_probe_open(start + Duration::from_secs(2));
    let after = session.late_probe_open(start + LATE_PROBE);
    session.probe_cursor_reported();

    assert_eq!(
        (inside, after, session.late_probe_until()),
        (true, false, None)
    );
}

#[test]
fn should_wake_up_for_the_nearest_deadline_and_only_for_the_exit_in_a_passthrough() {
    let start = Instant::now();
    let mut session = session_at(start);
    session.resize_applied(start);
    let nearest = session.next_deadline();
    session.child_exited(0, start);
    session.enter_passthrough();

    assert_eq!(
        (nearest, session.next_deadline()),
        (Some(start + RESIZE_DEBOUNCE), Some(start + EXIT_GRACE))
    );
}

#[test]
fn should_wake_for_each_source_of_a_deadline_on_its_own() {
    let start = Instant::now();
    let at = start + Duration::from_secs(1);
    let sources: [(&str, Arm, Instant); 9] = [
        ("nothing armed: the file poll", |_, _| {}, start + FILE_POLL),
        ("resize settle", |s, at| s.expire_resize_settle_at(at), at),
        (
            "insertion lock",
            |s, at| {
                let mut lock = InsertionLock::new(at, "git checkout".into(), "git chec".into());
                lock.expire_at(at, at + Duration::from_secs(5));
                s.lock = Some(lock);
            },
            at,
        ),
        ("llm schedule", |s, at| s.schedule_llm_request_at(at), at),
        ("spinner", |s, at| s.set_spinner_at(Some(at)), at),
        ("file poll", |s, at| s.expire_poll_at(at), at),
        (
            "child exit",
            |s, at| {
                s.exit.child_exited(0, at - EXIT_GRACE);
            },
            at,
        ),
        ("redraw grace", |s, at| s.set_redraw_until(Some(at)), at),
        ("held keys", |s, at| s.expire_hold_at(at), at),
    ];

    let woken: Vec<(&str, Option<Instant>)> = sources
        .iter()
        .map(|(name, arm, _)| {
            let mut session = session_at(start);
            arm(&mut session, at);
            (*name, session.next_deadline())
        })
        .collect();

    let expected: Vec<(&str, Option<Instant>)> = sources
        .iter()
        .map(|(name, _, wake)| (*name, Some(*wake)))
        .collect();
    assert_eq!(woken, expected);
}

#[test]
fn should_ask_for_a_changed_line_with_the_next_request_id() {
    let mut session = session_at_prompt("{}");

    let query = session.refresh(&screen(), line("git ch"), Instant::now());

    assert_eq!(
        query,
        Some(CompletionQuery::new(1, "git ch".into(), 6, false))
    );
}

#[test]
fn should_not_ask_again_for_an_unchanged_line() {
    let mut session = session_at_prompt("{}");
    session.refresh(&screen(), line("git ch"), Instant::now());

    let again = session.refresh(&screen(), line("git ch"), Instant::now());

    assert_eq!((again, session.request_id()), (None, 1));
}

#[test]
fn should_count_a_blank_line_as_a_request_but_ask_nothing_and_reset_the_menu() {
    let mut session = session_at_prompt("{}");
    session.refresh(&screen(), line("git ch"), Instant::now());

    let query = session.refresh(&screen(), line(" "), Instant::now());

    assert_eq!(
        (query, session.request_id(), session.menu().has_items()),
        (None, 2, false)
    );
}

#[test]
fn should_see_no_command_line_on_the_alternate_screen() {
    let mut session = session_at_prompt("{}");
    let alternate = ScreenState::new(ScreenStateParts {
        alt_screen: true,
        columns: 80,
        lines: 24,
        ..ScreenStateParts::default()
    });

    let query = session.refresh(&alternate, line("vim"), Instant::now());

    assert_eq!((query, session.edit_buffer().cloned()), (None, None));
}

#[test]
fn should_see_no_command_line_when_the_cursor_is_off_it() {
    let mut session = session_at_prompt("{}");
    let below_the_prompt = Some(EditBuffer::new("  git ch".into(), 8, false, false));

    let query = session.refresh(&screen(), below_the_prompt, Instant::now());

    assert_eq!((query, session.edit_buffer().cloned()), (None, None));
}

// slow_echo_keeps_the_insertion_in_the_basis, at the aggregate: no sleeping, the instants are given.
#[test]
fn should_keep_an_insertion_in_the_basis_while_the_shell_echoes_nothing_and_release_it_at_the_cap()
{
    let start = Instant::now();
    let mut session = session_at_prompt("{}");
    session.refresh(&screen(), line("git chec"), start);
    session.lock = Some(InsertionLock::new(
        start,
        "git checkout".into(),
        "git chec".into(),
    ));

    let held = session.refresh(&screen(), line("git chec"), start + INSERT_LOCK);
    let basis = session.basis();
    let released = session.refresh(&screen(), line("git chec"), start + Duration::from_secs(1));

    assert_eq!(
        (held, basis, session.has_insertion_lock(), released),
        (None, Some("git checkout".to_string()), false, None)
    );
}

#[test]
fn should_not_act_on_an_empty_line_before_the_prompt_redraw_grace_is_over() {
    let start = Instant::now();
    let mut session = session_at_prompt("{}");
    session.refresh(&screen(), line("git ch"), start);
    session.on_shell_event(&ShellEvent::NewCommand(None), start);

    let within_grace = session.refresh(&screen(), line(""), start + Duration::from_millis(10));
    let requests_within_grace = session.request_id();
    let after_grace = session.refresh(&screen(), line(""), start + REDRAW_GRACE);

    assert_eq!(
        (
            within_grace,
            requests_within_grace,
            after_grace,
            session.request_id()
        ),
        (None, 1, None, 2)
    );
}

#[test]
fn should_keep_the_menu_and_the_unchanged_line_over_a_prompt_redraw() {
    let start = Instant::now();
    let mut session = session_at_prompt("{}");
    session.refresh(&screen(), line("git ch"), start);

    let polls = session.on_shell_event(&ShellEvent::NewCommand(None), start);
    let again = session.refresh(&screen(), line("git ch"), start);

    assert_eq!((polls, again, session.request_id()), (true, None, 1));
}

#[test]
fn should_forget_what_was_sent_when_a_command_ends_so_the_same_line_is_asked_again() {
    let start = Instant::now();
    let mut session = session_at_prompt("{}");
    session.refresh(&screen(), line("git ch"), start);

    let polls = session.on_shell_event(&ShellEvent::CommandEnded, start);
    let again = session.refresh(&screen(), line("git ch"), start);

    assert_eq!((polls, again.map(|query| query.request())), (true, Some(2)));
}

#[test]
fn should_not_poll_the_files_for_a_command_that_starts() {
    let mut session = session_at_prompt("{}");

    let polls = session.on_shell_event(&ShellEvent::PreExec, Instant::now());

    assert!(!polls);
}

// llm_ghost_requested_for_commands_without_spec, at the aggregate.
#[test]
fn should_schedule_the_llm_request_for_an_error_reply_with_the_cursor_at_the_end_and_not_mid_word()
{
    let start = Instant::now();
    let mut session = session_at_prompt(
        r#"{"inline.source": "mock", "inline.profiles.mock": {"provider": "openai", "model": "m", "base_url": "http://127.0.0.1:9/v1"}}"#,
    );
    session.refresh(&screen(), line("zzzcmd foo"), start);

    session.apply_completion(
        CompletionResult::error(session.request_id(), "zzzcmd foo".into(), 10),
        start,
    );
    let at_end = session.llm_due_at();
    session.cancel_llm_schedule();
    session.apply_completion(
        CompletionResult::error(session.request_id(), "zzzcmd foo".into(), 3),
        start,
    );

    assert_eq!((at_end.is_some(), session.llm_due_at()), (true, None));
}

#[test]
fn should_drop_a_reply_for_an_older_request() {
    let start = Instant::now();
    let mut session = session_at_prompt("{}");
    session.refresh(&screen(), line("git ch"), start);
    session.refresh(&screen(), line("git che"), start);

    let older = session.apply_completion(comp("git ch", 1, vec![]).with_request_id(1), start);
    let latest = session.apply_completion(comp("git che", 1, vec![]).with_request_id(2), start);

    assert_eq!((older, latest), (false, true));
}

#[test]
fn should_be_drawable_on_a_plain_command_line_and_not_when_a_guard_holds() {
    let mut session = session_at_prompt("{}");
    session.refresh(&screen(), line("git ch"), Instant::now());
    let narrow = ScreenState::plain(9, 24);
    let in_string = ScreenState::new(ScreenStateParts {
        columns: 80,
        lines: 24,
        in_string: true,
        ..ScreenStateParts::default()
    });

    assert_eq!(
        (
            session.drawable(&screen()),
            session.drawable(&narrow),
            session.drawable(&in_string),
            session.suppressed(&narrow)
        ),
        (true, false, false, false)
    );
}

#[test]
fn should_hold_the_overlay_back_over_a_pwsh_list_view_only_for_a_non_empty_line() {
    let mut session = session_at_prompt("{}");
    session.tracker_mut().set_pwsh_list_view(true);
    session.refresh(&screen(), line("git ch"), Instant::now());
    let with_text = session.drawable(&screen());
    session.refresh(&screen(), line(""), Instant::now());
    let empty = session.drawable(&screen());

    assert_eq!((with_text, empty), (false, true));
}

// should_show_the_llm_ghost_text_of_the_current_request_behind_the_local_one, at the aggregate.
#[test]
fn should_draw_the_llm_ghost_text_of_the_current_request_behind_the_local_one() {
    let start = Instant::now();
    let mut session = session_at_prompt("{}");
    session.refresh(&screen(), line("git sta"), start);
    session.expect_llm_reply(session.request_id());
    let request = session.request_id();

    session.accept_llm_reply(request, Some("tus".into()));
    let from_the_current_request = session.ghost_text(false, &screen());
    session.accept_llm_reply(request + 1, Some("x".into()));
    let after_another_request = session.ghost_text(false, &screen());
    session.accept_llm_reply(request, None);
    let after_an_empty_reply = session.ghost_text(false, &screen());
    session.accept_llm_reply(request, Some("tus".into()));
    session.apply_completion(
        comp("git sta", 1, vec![])
            .with_request_id(request)
            .with_ghost(Some("sh".into())),
        start,
    );
    let with_a_local_ghost_text = session.ghost_text(false, &screen());

    assert_eq!(
        (
            from_the_current_request,
            after_another_request,
            after_an_empty_reply,
            with_a_local_ghost_text
        ),
        (
            Some("tus".to_string()),
            Some("tus".to_string()),
            None,
            Some("sh".to_string())
        )
    );
}

// keys_after_an_unmodelled_key_wait_for_its_echo, first scenario, at the aggregate: Enter is held behind Backspace.
#[test]
fn should_hold_enter_behind_an_unmodelled_backspace_until_its_reply_came() {
    let start = Instant::now();
    let mut session = session_at_prompt("{}");
    let subcommands = |query: &str| {
        ["checkout", "cherry-pick"]
            .iter()
            .map(|name| item(name, SuggestionKind::Subcommand, query))
            .collect::<Vec<_>>()
    };
    session.refresh(&screen(), line("git che"), start);
    for _ in 0..2 {
        // the first reply after a reset only arms the menu
        session.apply_completion(
            comp("git che", 1, subcommands("che")).with_request_id(1),
            start,
        );
    }
    session.forward_key(&Key::new(KeyCode::Backspace, Modifiers::default()));

    let route = session.route_key(
        &Key::new(KeyCode::Enter, Modifiers::default()),
        0,
        &screen(),
    );
    session.hold_keys(b"\r", start);
    let before_the_reply = session.release_held_keys(start);
    session.refresh(&screen(), line("git ch"), start);
    let latest = session.request_id();
    session.apply_completion(
        comp("git ch", 1, subcommands("ch")).with_request_id(latest),
        start,
    );
    let after_the_reply = session.release_held_keys(start);

    assert_eq!(
        (route, before_the_reply, after_the_reply),
        (KeyRoute::Hold, None, Some(b"\r".to_vec()))
    );
}

#[test]
fn should_tick_the_spinner_only_while_a_reply_is_loading() {
    let start = Instant::now();
    let judged_at = start + Duration::from_secs(1);
    let mut session = session_at_prompt("{}");
    session.refresh(&screen(), line("git ch"), start);
    session.apply_completion(
        comp("git ch", 1, vec![])
            .with_request_id(1)
            .with_loading(true),
        start,
    );

    let before_the_tick = session.tick_spinner(start, judged_at);
    let while_loading = session.tick_spinner(start + SPINNER_TICK, judged_at);
    let frame_while_loading = session.spinner_frame();
    session.apply_completion(
        comp("git ch", 1, vec![]).with_request_id(1),
        start + SPINNER_TICK,
    );
    let once_loaded = session.tick_spinner(start + SPINNER_TICK * 2, judged_at);

    assert_eq!(
        (
            before_the_tick,
            while_loading,
            frame_while_loading,
            once_loaded,
            session.spinner_frame()
        ),
        (false, true, 1, false, 1)
    );
}

#[test]
fn should_take_the_llm_request_once_its_debounce_ran_out() {
    let start = Instant::now();
    let mut session = session_at_prompt(
        r#"{"inline.source": "mock", "inline.profiles.mock": {"provider": "openai", "model": "m", "base_url": "http://127.0.0.1:9/v1"}}"#,
    );
    session.refresh(&screen(), line("zzzcmd foo"), start);
    session.apply_completion(
        CompletionResult::error(session.request_id(), "zzzcmd foo".into(), 10),
        start,
    );
    let due = session.llm_due_at().expect("the debounce was armed");

    let too_early = session.take_due_llm_request(due - Duration::from_millis(1));
    let taken = session.take_due_llm_request(due);
    let again = session.take_due_llm_request(due);
    let reply_is_awaited = session.accept_llm_reply(1, Some("bar".into()));

    assert_eq!(
        (too_early, taken, again, reply_is_awaited),
        (None, Some((1, "zzzcmd foo".to_string())), None, true)
    );
}

#[test]
fn should_poll_the_files_once_the_interval_passed_and_arm_the_next_poll() {
    let start = Instant::now();
    let mut session = session_at(start);

    let too_early = session.poll_due(start + FILE_POLL - Duration::from_millis(1));
    let due = session.poll_due(start + FILE_POLL);
    let at_once_again = session.poll_due(start + FILE_POLL);

    assert_eq!(
        (too_early, due, at_once_again, session.next_deadline()),
        (false, true, false, Some(start + FILE_POLL * 2))
    );
}

#[test]
fn should_report_the_exit_once_the_child_exited_and_the_output_had_ended() {
    let start = Instant::now();
    let mut session = session_at(start);
    let before_any_report = session.exit_code();

    let waits_for_the_child = session.shell_output_ended();
    let waits_for_more_output = session.child_exited(7, start);

    assert_eq!(
        (
            before_any_report,
            waits_for_the_child,
            waits_for_more_output,
            session.exit_code(),
            session.exit_grace_over(start)
        ),
        (0, true, false, 7, false)
    );
}

#[test]
fn should_keep_the_ghost_text_and_not_poll_the_files_when_the_shell_changes_directory() {
    let start = Instant::now();
    let mut session = session_at_prompt("{}");
    session.refresh(&screen(), line("git sta"), start);
    session.expect_llm_reply(session.request_id());
    session.accept_llm_reply(session.request_id(), Some("tus".into()));
    let before = session.ghost_text(false, &screen());

    let polls = session.on_shell_event(&ShellEvent::DirectoryChanged("/work".into()), start);

    assert_eq!(
        (polls, session.ghost_text(false, &screen())),
        (false, before)
    );
}
