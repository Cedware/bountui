use ratatui::buffer::Buffer;
use ratatui::layout::{Alignment, Constraint, Flex, Layout, Rect};
use ratatui::prelude::{Line, Span, Stylize, Widget};
use ratatui::widgets::{Block, Clear, Paragraph, Wrap};

pub struct Alert {
    title: String,
    message: String,
}

impl Alert {
    pub fn new(title: String, message: String) -> Self {
        Self { title, message }
    }
}

impl Widget for Alert {
    fn render(self, area: Rect, buf: &mut Buffer)
    where
        Self: Sized,
    {
        let vertical = Layout::vertical([Constraint::Percentage(50)]).flex(Flex::Center);
        let horizontal = Layout::horizontal([Constraint::Percentage(50)]).flex(Flex::Center);
        let [area] = vertical.areas(area);
        let [area] = horizontal.areas(area);

        let block = Block::bordered()
            .light_blue()
            .on_black()
            .title_alignment(Alignment::Center)
            .title(Span::from(format!(" {} ", self.title)).bold());

        let [_, text_area, _, button_area, _] = Layout::vertical([
            Constraint::Length(1),
            Constraint::Fill(1),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
        ])
        .areas(block.inner(area));

        let lines: Vec<Line> = self.message.lines().map(Line::raw).collect();
        let paragraph = Paragraph::new(lines)
            .alignment(Alignment::Center)
            .wrap(Wrap::default());

        let ok_buttons = Span::from("    Ok    ").bold().reversed();
        let button_paragraph = Paragraph::new(Line::from(ok_buttons)).alignment(Alignment::Center);

        Clear.render(area, buf);
        block.render(area, buf);
        paragraph.render(text_area, buf);
        button_paragraph.render(button_area, buf);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_cli_message_is_fully_visible() {
        let message = format!(
            "Authentication failed. Please try again.\nReason: {}",
            crate::boundary::Error::CliNotFound
        );

        assert_message_visible(message);
    }

    #[test]
    fn cli_error_message_is_fully_visible() {
        let error = crate::boundary::Error::CliError(
            Some(1),
            "Error looking up primary auth method ID for the global scope.".to_string(),
        );
        let message = format!("Authentication failed. Please try again.\nReason: {error}");

        assert_message_visible(message);
    }

    fn assert_message_visible(message: String) {
        for (width, height) in [(80, 24), (100, 20), (152, 38)] {
            let area = Rect::new(0, 0, width, height);
            let mut buffer = Buffer::empty(area);
            Alert::new("Authentication failed".to_string(), message.clone())
                .render(area, &mut buffer);

            let content: String = buffer.content().iter().map(|cell| cell.symbol()).collect();
            let text = content.replace('│', " ");
            let text = text.split_whitespace().collect::<Vec<_>>().join(" ");

            assert!(
                text.contains(&message.split_whitespace().collect::<Vec<_>>().join(" ")),
                "Alert text was clipped at {width}x{height}: {content}"
            );
            assert!(text.contains("Ok"), "{content}");
        }
    }
}
