use iced::widget::{button, column, container, row, text, text_input};
use iced::{Border, Element, Length};

use crate::state::{AppState, Message};
use crate::theme::{Palette, card_style, surface_alt_style};
use crate::types::Screen;

struct ToolEntry {
    name: &'static str,
    desc: &'static str,
    target: Screen,
    sub: &'static str,
}

const TOOLS: &[ToolEntry] = &[
    ToolEntry { name: "Dọn rác ổ đĩa", desc: "Xóa tệp tạm, cache trình duyệt & Windows Update", target: Screen::CleanUp, sub: "disk" },
    ToolEntry { name: "Sửa Registry", desc: "Quét và sửa khóa Registry lỗi hoặc mồ côi", target: Screen::CleanUp, sub: "registry" },
    ToolEntry { name: "Tìm file trùng lặp", desc: "Giải phóng dung lượng từ các bản sao giống nhau", target: Screen::CleanUp, sub: "duplicates" },
    ToolEntry { name: "DiskMap", desc: "Trực quan hóa dung lượng từng thư mục trên ổ đĩa", target: Screen::DiskMap, sub: "" },
    ToolEntry { name: "Chống phân mảnh & SSD Trim", desc: "Tối ưu tốc độ đọc ghi ổ cứng", target: Screen::Optimize, sub: "defrag" },
    ToolEntry { name: "Tối ưu Internet", desc: "Tinh chỉnh TCP/IP và DNS giảm độ trễ mạng", target: Screen::Optimize, sub: "internet" },
    ToolEntry { name: "Quản lý khởi động", desc: "Tắt ứng dụng làm chậm quá trình bật máy", target: Screen::SpeedUp, sub: "startup" },
    ToolEntry { name: "Xóa dấu vết riêng tư", desc: "Bảo vệ lịch sử duyệt web và dữ liệu cá nhân", target: Screen::Protect, sub: "privacy" },
    ToolEntry { name: "File Shredder", desc: "Hủy tệp vĩnh viễn không thể khôi phục", target: Screen::Protect, sub: "shredder" },
    ToolEntry { name: "Trung tâm cứu hộ", desc: "Tạo và khôi phục điểm an toàn hệ thống", target: Screen::RescueCenter, sub: "" },
];

pub fn view<'a>(state: &'a AppState) -> Element<'a, Message> {
    let p = Palette::from_mode(state.theme_mode);
    let q = state.tools_search.to_lowercase();

    let search = text_input("Tìm kiếm công cụ...", &state.tools_search)
        .on_input(Message::ToolsSearchChanged)
        .padding(10)
        .width(Length::Fill);

    let filtered: Vec<&ToolEntry> = TOOLS
        .iter()
        .filter(|t| q.is_empty() || t.name.to_lowercase().contains(&q) || t.desc.to_lowercase().contains(&q))
        .collect();

    let mut rows_col = column![].spacing(10);
    for chunk in filtered.chunks(2) {
        let mut r = row![].spacing(10);
        for tool in chunk {
            r = r.push(
                button(
                    container(
                        column![
                            text(tool.name).size(15).color(p.blue),
                            text(tool.desc).size(12).color(p.text_muted),
                        ]
                        .spacing(6),
                    )
                    .width(Length::Fill)
                    .padding(14)
                    .style(surface_alt_style(p)),
                )
                .width(Length::FillPortion(1))
                .padding(0)
                .style(button::text)
                .on_press(Message::NavigateSub(tool.target, tool.sub)),
            );
        }
        rows_col = rows_col.push(r);
    }

    container(column![text("Tất cả công cụ").size(17).color(p.text), search, rows_col].spacing(14))
        .width(Length::Fill)
        .padding(18)
        .style(card_style(p))
        .into()
}
