use super::{UNPROTECTED_WARNING, clean};
use crate::app::ports::{ExportSink, MailStore};
use crate::app::{export, toggle_group};
use crate::domain::cleanup::{Group, Selection, Totals, View, human_size};
use crate::domain::message::Summary;
use anyhow::Result;
use ratatui::crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use ratatui::layout::{Constraint, Layout};
use ratatui::style::{Color, Modifier, Style};
use ratatui::widgets::{Block, Paragraph, Row, Table, TableState, Tabs};
use ratatui::{DefaultTerminal, Frame};

const PAGE: usize = 20;
const HELP: &str =
    "space mark  enter open  esc back  tab next view  e export  q quit  (* starred/important)";

enum List {
    Groups(Vec<Group>),
    Messages(Vec<Summary>),
}

struct App<'a> {
    store: &'a dyn MailStore,
    sink: &'a dyn ExportSink,
    view: usize,
    /// The group being looked into.
    open: Option<Group>,
    list: List,
    table: TableState,
    /// Row to return to when the open group is closed.
    back_to: usize,
    totals: Totals,
    status: String,
}

pub fn run(store: &dyn MailStore, sink: &dyn ExportSink) -> Result<()> {
    let mut app = App {
        store,
        sink,
        view: 0,
        open: None,
        list: List::Groups(Vec::new()),
        table: TableState::default().with_selected(0),
        back_to: 0,
        totals: Totals::default(),
        status: String::new(),
    };
    app.reload()?;
    let mut terminal = ratatui::init();
    let result = app.event_loop(&mut terminal);
    ratatui::restore();
    result
}

impl App<'_> {
    fn event_loop(&mut self, terminal: &mut DefaultTerminal) -> Result<()> {
        loop {
            terminal.draw(|frame| self.draw(frame))?;
            let Event::Key(key) = event::read()? else {
                continue;
            };
            if key.kind != KeyEventKind::Press {
                continue;
            }
            let ctrl_c =
                key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL);
            if ctrl_c || key.code == KeyCode::Char('q') {
                return Ok(());
            }
            self.on_key(key.code)?;
        }
    }

    fn reload(&mut self) -> Result<()> {
        let view = View::ALL[self.view];
        self.list = match &self.open {
            Some(group) => List::Messages(self.store.messages(&group.selection)?),
            None if view == View::Largest => List::Messages(self.store.messages(&Selection::All)?),
            None => List::Groups(self.store.groups(view)?),
        };
        self.totals = self.store.totals()?;
        self.select(self.row());
        Ok(())
    }

    fn row(&self) -> usize {
        self.table.selected().unwrap_or(0)
    }

    fn select(&mut self, row: usize) {
        let rows = match &self.list {
            List::Groups(groups) => groups.len(),
            List::Messages(messages) => messages.len(),
        };
        self.table.select(Some(row.min(rows.saturating_sub(1))));
    }

    fn switch_view(&mut self, view: usize) -> Result<()> {
        self.view = view % View::ALL.len();
        self.open = None;
        self.table = TableState::default().with_selected(0);
        self.reload()
    }

    fn on_key(&mut self, code: KeyCode) -> Result<()> {
        self.status.clear();
        let views = View::ALL.len();
        match code {
            KeyCode::Down | KeyCode::Char('j') => self.select(self.row() + 1),
            KeyCode::Up | KeyCode::Char('k') => self.select(self.row().saturating_sub(1)),
            KeyCode::PageDown => self.select(self.row() + PAGE),
            KeyCode::PageUp => self.select(self.row().saturating_sub(PAGE)),
            KeyCode::Home => self.select(0),
            KeyCode::End => self.select(usize::MAX),
            KeyCode::Tab | KeyCode::Right => self.switch_view(self.view + 1)?,
            KeyCode::BackTab | KeyCode::Left => self.switch_view(self.view + views - 1)?,
            KeyCode::Char(c @ '1'..='6') => self.switch_view(c as usize - '1' as usize)?,
            KeyCode::Enter => self.open_group()?,
            KeyCode::Esc | KeyCode::Backspace => self.close_group()?,
            KeyCode::Char(' ') => self.toggle_mark()?,
            KeyCode::Char('e') => self.export(),
            _ => {}
        }
        Ok(())
    }

    fn open_group(&mut self) -> Result<()> {
        let List::Groups(groups) = &self.list else {
            return Ok(());
        };
        let Some(group) = groups.get(self.row()) else {
            return Ok(());
        };
        self.open = Some(group.clone());
        self.back_to = self.row();
        self.table = TableState::default().with_selected(0);
        self.reload()
    }

    fn close_group(&mut self) -> Result<()> {
        if self.open.take().is_some() {
            self.table = TableState::default().with_selected(self.back_to);
            self.reload()?;
        }
        Ok(())
    }

    fn toggle_mark(&mut self) -> Result<()> {
        let row = self.row();
        match &self.list {
            List::Groups(groups) => {
                if let Some(group) = groups.get(row) {
                    toggle_group(self.store, group)?;
                }
            }
            List::Messages(messages) => {
                if let Some(message) = messages.get(row)
                    && !self.store.toggle_message(message)?
                {
                    self.status = "The mailbox changed, so nothing was marked".into();
                }
            }
        }
        self.reload()
    }

    fn export(&mut self) {
        self.status = match export(self.store, self.sink) {
            Ok(done) => format!(
                "Turn off Gmail conversation view first! Exported {} messages, {} searches",
                done.messages, done.queries
            ),
            Err(error) => format!("Export failed: {error:#}"),
        };
    }

    fn draw(&mut self, frame: &mut Frame) {
        let [tabs, body, footer] = Layout::vertical([
            Constraint::Length(3),
            Constraint::Min(3),
            Constraint::Length(2),
        ])
        .areas(frame.area());
        let bold = Style::new().add_modifier(Modifier::BOLD);
        let totals = self.totals;

        let titles = View::ALL
            .iter()
            .enumerate()
            .map(|(i, view)| format!("{} {}", i + 1, view.title()));
        let header = format!(" {} messages, {} ", totals.count, human_size(totals.bytes));
        frame.render_widget(
            Tabs::new(titles)
                .select(self.view)
                .highlight_style(bold.fg(Color::Cyan))
                .block(Block::bordered().title(header)),
            tabs,
        );

        let title = self
            .open
            .as_ref()
            .map(|g| format!(" {} (biggest first) ", clean(&g.name)))
            .unwrap_or_default();
        let table = match &self.list {
            List::Groups(groups) => group_table(groups),
            List::Messages(messages) => message_table(messages),
        }
        .block(Block::bordered().title(title))
        .row_highlight_style(Style::new().add_modifier(Modifier::REVERSED));
        frame.render_stateful_widget(table, body, &mut self.table);

        let summary = if self.status.is_empty() && totals.protection_unknown {
            UNPROTECTED_WARNING.to_string()
        } else if self.status.is_empty() {
            format!(
                "Marked: {} messages, {}",
                totals.marked,
                human_size(totals.marked_bytes)
            )
        } else {
            self.status.clone()
        };
        frame.render_widget(Paragraph::new(format!("{summary}\n{HELP}")), footer);
    }
}

fn group_table(groups: &[Group]) -> Table<'static> {
    let rows = groups.iter().map(|group| {
        let mark = match group.marked {
            0 => "[ ]",
            n if n >= group.count => "[x]",
            _ => "[~]",
        };
        Row::new([
            mark.to_string(),
            human_size(group.bytes),
            group.count.to_string(),
            clean(&group.name),
        ])
    });
    let widths = [
        Constraint::Length(3),
        Constraint::Length(9),
        Constraint::Length(8),
        Constraint::Fill(1),
    ];
    Table::new(rows, widths).header(header_row(["", "Size", "Messages", "Group"]))
}

fn message_table(messages: &[Summary]) -> Table<'static> {
    let rows = messages.iter().map(|m| {
        Row::new([
            if m.marked { "[x]" } else { "[ ]" }.to_string(),
            human_size(m.size),
            m.date.chars().take(10).collect(),
            if m.protected { "*" } else { "" }.to_string(),
            clean(&m.sender),
            clean(&m.subject),
        ])
    });
    let widths = [
        Constraint::Length(3),
        Constraint::Length(9),
        Constraint::Length(10),
        Constraint::Length(1),
        Constraint::Percentage(25),
        Constraint::Fill(1),
    ];
    Table::new(rows, widths).header(header_row(["", "Size", "Date", "", "From", "Subject"]))
}

fn header_row<const N: usize>(titles: [&'static str; N]) -> Row<'static> {
    Row::new(titles).style(Style::new().add_modifier(Modifier::BOLD))
}
