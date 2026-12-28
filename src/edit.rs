use super::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Limit {
    // A name can use the space still available at the cursor. A partial
    // date, number, EXE name or VCP code could mean something else.
    Text(usize),
    Exact(usize),
}
impl Limit {
    pub fn count(self) -> usize {
        match self {
            Self::Text(n) | Self::Exact(n) => n,
        }
    }
    fn correction(self, previous: &str, value: &str, caret: usize) -> Option<(String, usize)> {
        let max = self.count();
        let count = value.chars().count();
        // Keep pre-existing longer values editable without silently trimming
        // them when a configuration or an import preview is opened.
        if count <= max || previous.chars().count() >= count {
            return None;
        }
        if matches!(self, Self::Exact(_)) {
            return Some((
                previous.to_owned(),
                caret.min(previous.encode_utf16().count()),
            ));
        }
        // EM_GETSEL counts UTF-16 units. Preserve the text after an insertion
        // and cut only at a Unicode scalar boundary, like workspace::clean.
        let mut units = 0;
        let head = value
            .chars()
            .take_while(|c| {
                units += c.len_utf16();
                units <= caret
            })
            .count();
        let tail = count - head;
        let keep = if tail <= max { max - tail } else { max };
        let mut out: String = value.chars().take(keep).collect();
        let pos = out.encode_utf16().count();
        if tail <= max {
            out.extend(value.chars().skip(head));
        }
        Some((out, pos))
    }
}
impl App {
    pub fn edit_limit(&self, field: usize) -> Limit {
        use Dialog::*;
        use Limit::*;
        match self.dialog {
            Some(Profile(_)) if field >= assignments::FIRST_LEVEL => Exact(3),
            Some(Profile(_)) if field == 100 => Exact(21),
            Some(Profile(_) | Group(_)) => Text(workspace::NAME_LIMIT),
            Some(Import) => Text(import::NAME_LIMIT),
            Some(Rule(_)) if field == program_list::SEARCH => Text(workspace::PROGRAM_LIMIT),
            Some(Rule(_)) => Exact(workspace::PROGRAM_LIMIT),
            Some(Vacation) => Exact(10),
            Some(Schedule(_) | Location) if field == planner::FIND => Text(80),
            Some(Schedule(_)) => match field {
                0 => Text(workspace::NAME_LIMIT),
                1 => Exact(5),
                2 => Exact(10),
                11 => Exact(4), // -720
                12 => Exact(3), // 720 minutes
                _ => Exact(24), // coordinates
            },
            Some(Location) => Exact(24),
            _ => match self.page {
                Page::Inputs if field % SOURCE_FIELDS != SOURCE_CODE => Text(workspace::NAME_LIMIT),
                Page::Diagnostics | Page::Inputs => Exact(4), // 0xFF
                Page::Controls if field == 13 => Exact(7),    // #RRGGBB
                Page::Controls => Exact(3),
                Page::News => Text(128),
                _ => Text(256),
            },
        }
    }
}

// Handle the native edit synchronously, including paste and selection
// replacement. Repainting is posted so a change cannot destroy its own EDIT.
pub fn changed(parent: HWND, id: usize, h: HWND) {
    if !APP.with_borrow(Option::is_some) {
        return; // field installation during sync
    }
    let Some(n) = node(id) else { return };
    let Act::Field(index) = n.action else { return };
    let text = content(h);
    let limit = n.limit;
    let caret = unsafe { SendMessageW(h, EM_GETSEL, 0, 0) as usize & 0xffff };
    let correction = limit.correction(&n.value, &text, caret);
    let overflow = correction.is_some();
    if let Some((replacement, pos)) = correction {
        // SetWindowTextW can synchronously send another EN_CHANGE. The
        // replacement already fits, so the nested notification is harmless.
        unsafe {
            SetWindowTextW(h, wide(&replacement).as_ptr());
            SendMessageW(h, EM_SETSEL, pos, pos as isize);
        }
    } else {
        CURRENT.with_borrow_mut(|s| s.nodes[id - 1].value = text);
    }
    let redraw = APP.with_borrow_mut(|app| {
        let Some(a) = app else { return false };
        if overflow {
            let key = if matches!(limit, Limit::Text(_)) {
                "fieldFull"
            } else {
                "fieldRejected"
            };
            a.notify(key, true);
            a.notice = a.notice.replace("{limit}", &limit.count().to_string());
            a.limit_field = Some(index);
        } else if a.limit_field == Some(index) {
            a.notify("", false);
        }
        overflow
            || a.page == Page::Controls
            || a.program_list.is_some()
            || a.dialog.is_some()
            || matches!(a.page, Page::News | Page::Inputs | Page::Diagnostics)
    });
    if redraw {
        unsafe {
            PostMessageW(parent, FILTER, 0, 0);
        }
    }
}
