use std::net::{IpAddr, Ipv6Addr};

use laravel::validation::invalid;

fn escape_html(input: &str) -> String {
    let mut output = String::with_capacity(input.len());
    for character in input.chars() {
        match character {
            '&' => output.push_str("&amp;"),
            '<' => output.push_str("&lt;"),
            '>' => output.push_str("&gt;"),
            '"' => output.push_str("&quot;"),
            '\'' => output.push_str("&#39;"),
            other => output.push(other),
        }
    }
    output
}

fn is_public_ip(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(ipv4) => {
            let octets = ipv4.octets();
            !(ipv4.is_loopback()
                || ipv4.is_private()
                || ipv4.is_link_local()
                || ipv4.is_broadcast()
                || ipv4.is_documentation()
                || ipv4.is_unspecified()
                || ipv4.is_multicast()
                || octets[0] == 0
                || (octets[0] == 100 && (64..=127).contains(&octets[1]))
                || (octets[0] == 192 && octets[1] == 0 && octets[2] == 0)
                || (octets[0] == 198 && (octets[1] == 18 || octets[1] == 19))
                || octets[0] >= 224)
        }
        IpAddr::V6(ipv6) => {
            let segments = ipv6.segments();
            if (segments[0] & 0xe000) != 0x2000 {
                return false;
            }
            if segments[0] == 0x2001 && (segments[1] < 0x0200 || segments[1] == 0x0db8) {
                return false;
            }
            !(segments[0] == 0x2002 || (segments[0] == 0x3fff && segments[1] < 0x1000))
        }
    }
}

fn host_is_public(host: &str) -> bool {
    let host = host.trim_end_matches('.').to_ascii_lowercase();
    if host.is_empty()
        || host == "localhost"
        || host.ends_with(".localhost")
        || host.ends_with(".local")
        || host.ends_with(".internal")
        || host.ends_with(".home.arpa")
    {
        return false;
    }

    if let Ok(ip) = host.parse::<IpAddr>() {
        return is_public_ip(ip);
    }
    if looks_like_ipv4_number(&host) {
        return false;
    }

    host.contains('.')
        && host
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || character == '-' || character == '.')
        && !host.split('.').any(|label| label.is_empty())
}

/// Whether every label looks like an IPv4 number, which browsers may resolve as a
/// shorthand address such as `127.1`, `0177.0.0.1`, or `0x7f.0.0.1`.
fn looks_like_ipv4_number(host: &str) -> bool {
    host.split('.').all(|label| {
        if let Some(hex) = label.strip_prefix("0x").or_else(|| label.strip_prefix("0X")) {
            !hex.is_empty() && hex.chars().all(|character| character.is_ascii_hexdigit())
        } else {
            !label.is_empty() && label.chars().all(|character| character.is_ascii_digit())
        }
    })
}

fn valid_port(port: &str) -> bool {
    !port.is_empty()
        && port.chars().all(|character| character.is_ascii_digit())
        && matches!(port.parse::<u16>(), Ok(1..=u16::MAX))
}

/// Validate that a URL uses HTTP(S) and points at a public host, returning the
/// cleaned URL and the favicon URL derived from it.
pub fn public_link_url(raw: &str) -> Option<(String, String)> {
    let raw = raw.trim();
    let (scheme, rest) = raw.split_once("://")?;
    let scheme = scheme.to_ascii_lowercase();
    if scheme != "http" && scheme != "https" {
        return None;
    }

    let authority_end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let authority = &rest[..authority_end];
    if authority.is_empty() || authority.contains('@') {
        return None;
    }

    let (host, port) = if let Some(without_open) = authority.strip_prefix('[') {
        let (host, after_close) = without_open.split_once(']')?;
        if host.parse::<Ipv6Addr>().is_err() {
            return None;
        }
        let port = if after_close.is_empty() {
            None
        } else {
            Some(after_close.strip_prefix(':')?)
        };
        (host, port)
    } else {
        match authority.split_once(':') {
            Some((host, port)) => (host, Some(port)),
            None => (authority, None),
        }
    };
    if port.is_some_and(|port| !valid_port(port)) {
        return None;
    }
    if !host_is_public(host) {
        return None;
    }

    let url = format!("{scheme}://{rest}");
    let icon = format!("{scheme}://{authority}/favicon.ico");
    Some((url, icon))
}

pub fn ensure_public_link(raw: &str) -> laravel::Result<(String, String)> {
    match public_link_url(raw) {
        Some(link) => Ok(link),
        None => invalid!(links => "O endereço tem de usar HTTP(S) e apontar para um domínio público."),
    }
}

fn inline(input: &str) -> String {
    let chars: Vec<char> = input.chars().collect();
    let mut output = String::new();
    let mut index = 0;

    while index < chars.len() {
        match chars[index] {
            '`' => {
                if let Some(end) = chars[index + 1..].iter().position(|character| *character == '`') {
                    let code: String = chars[index + 1..index + 1 + end].iter().collect();
                    output.push_str("<code>");
                    output.push_str(&escape_html(&code));
                    output.push_str("</code>");
                    index += end + 2;
                } else {
                    output.push('`');
                    index += 1;
                }
            }
            '*' if index + 1 < chars.len() && chars[index + 1] == '*' => {
                if let Some(end) = find_pair(&chars, index + 2, "**") {
                    let inner: String = chars[index + 2..end].iter().collect();
                    output.push_str("<strong>");
                    output.push_str(&escape_html(&inner));
                    output.push_str("</strong>");
                    index = end + 2;
                } else {
                    output.push('*');
                    index += 1;
                }
            }
            '[' => {
                let rest: String = chars[index..].iter().collect();
                if let Some((label, url, consumed)) = parse_link(&rest) {
                    if let Some((url, _)) = public_link_url(url) {
                        output.push_str("<a href=\"");
                        output.push_str(&escape_html(&url));
                        output.push_str("\" rel=\"noopener noreferrer\">");
                        output.push_str(&escape_html(label));
                        output.push_str("</a>");
                    } else {
                        output.push_str(&escape_html(label));
                    }
                    index += consumed;
                } else {
                    output.push('[');
                    index += 1;
                }
            }
            other => {
                output.push_str(&escape_html(&other.to_string()));
                index += 1;
            }
        }
    }

    output
}

fn find_pair(chars: &[char], from: usize, needle: &str) -> Option<usize> {
    let needle: Vec<char> = needle.chars().collect();
    if needle.is_empty() || from + needle.len() > chars.len() {
        return None;
    }
    (from..=chars.len() - needle.len()).find(|start| chars[*start..*start + needle.len()] == needle[..])
}

fn parse_link(input: &str) -> Option<(&str, &str, usize)> {
    let close_label = input.find(']')?;
    if !input[close_label + 1..].starts_with('(') {
        return None;
    }
    let label = &input[1..close_label];
    let url_start = close_label + 2;
    let close_url = input[url_start..].find(')')? + url_start;
    let url = &input[url_start..close_url];
    Some((label, url, close_url + 1))
}

pub fn render_markdown(input: &str) -> String {
    let lines: Vec<&str> = input.lines().collect();
    let mut output = String::new();
    let mut index = 0;

    while index < lines.len() {
        let line = lines[index];
        let trimmed = line.trim();

        if trimmed.is_empty() {
            index += 1;
            continue;
        }

        if trimmed.starts_with("```") {
            index += 1;
            let mut code = Vec::new();
            while index < lines.len() && !lines[index].trim().starts_with("```") {
                code.push(lines[index]);
                index += 1;
            }
            if index < lines.len() {
                index += 1;
            }
            output.push_str("<pre><code>");
            output.push_str(&escape_html(&code.join("\n")));
            output.push_str("</code></pre>\n");
            continue;
        }

        if let Some((level, text)) = heading(trimmed) {
            output.push_str(&format!("<h{level}>{}</h{level}>\n", inline(text)));
            index += 1;
            continue;
        }

        if list_marker(trimmed).is_some() {
            let ordered = ordered_list(trimmed);
            let tag = if ordered { "ol" } else { "ul" };
            output.push_str(&format!("<{tag}>\n"));
            while index < lines.len() {
                let item = lines[index].trim();
                let Some(text) = list_marker(item) else {
                    break;
                };
                output.push_str("<li>");
                output.push_str(&inline(text));
                output.push_str("</li>\n");
                index += 1;
            }
            output.push_str(&format!("</{tag}>\n"));
            continue;
        }

        let mut paragraph = Vec::new();
        while index < lines.len() {
            let next = lines[index].trim();
            if next.is_empty() || heading(next).is_some() || list_marker(next).is_some() || next.starts_with("```") {
                break;
            }
            paragraph.push(next);
            index += 1;
        }
        output.push_str("<p>");
        output.push_str(&inline(&paragraph.join(" ")));
        output.push_str("</p>\n");
    }

    output
}

fn heading(line: &str) -> Option<(usize, &str)> {
    let count = line.chars().take_while(|character| *character == '#').count();
    if (1..=6).contains(&count) {
        let rest = &line[count..];
        if let Some(text) = rest.strip_prefix(' ') {
            return Some((count, text.trim()));
        }
    }
    None
}

fn ordered_list(line: &str) -> bool {
    let digits = line.chars().take_while(char::is_ascii_digit).count();
    digits > 0 && line[digits..].starts_with(". ")
}

fn list_marker(line: &str) -> Option<&str> {
    if let Some(rest) = line.strip_prefix("- ").or_else(|| line.strip_prefix("* ")) {
        return Some(rest);
    }
    if ordered_list(line) {
        let digits = line.chars().take_while(char::is_ascii_digit).count();
        return Some(&line[digits + 2..]);
    }
    None
}
