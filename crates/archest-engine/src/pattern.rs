//! Unified regular expression engine with linear-time `regex::Regex` fast path
//! and recursive ECMA/PCRE backtracking fallback for look-around assertions (`(?=...)`, `(?!...)`).

use regex::Regex;

#[derive(Debug, Clone)]
pub enum PatternMatcher {
  Standard(Regex),
  Backtracking(BacktrackRegex),
}

impl PatternMatcher {
  pub fn new(pattern: &str) -> Result<Self, String> {
    if !contains_lookaround(pattern) {
      if let Ok(re) = Regex::new(pattern) {
        return Ok(Self::Standard(re));
      }
    }
    let bt = BacktrackRegex::compile(pattern)?;
    Ok(Self::Backtracking(bt))
  }

  pub fn is_match(&self, haystack: &str) -> bool {
    match self {
      Self::Standard(re) => re.is_match(haystack),
      Self::Backtracking(bt) => bt.is_match(haystack),
    }
  }

  /// Extracts the first capture group (`group(1)`) if matched, used by `locate_slices`.
  pub fn capture_first<'a>(&self, haystack: &'a str) -> Option<&'a str> {
    match self {
      Self::Standard(re) => re
        .captures(haystack)
        .and_then(|caps| caps.get(1))
        .map(|m| m.as_str()),
      Self::Backtracking(bt) => bt.capture_first(haystack),
    }
  }
}

fn contains_lookaround(pattern: &str) -> bool {
  let bytes = pattern.as_bytes();
  let mut idx = 0;
  let mut in_class = false;
  while idx < bytes.len() {
    match bytes[idx] {
      b'\\' => {
        idx += 2;
        continue;
      }
      b'[' => in_class = true,
      b']' => in_class = false,
      b'(' if !in_class
        && idx + 2 < bytes.len()
        && bytes[idx + 1] == b'?'
        && (bytes[idx + 2] == b'=' || bytes[idx + 2] == b'!') =>
      {
        return true;
      }
      _ => {}
    }
    idx += 1;
  }
  false
}

// ---------------------------------------------------------------------------
// Compact ECMA-compatible backtracking regex fallback (for look-arounds)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone)]
pub struct BacktrackRegex {
  root: Expr,
  capture_count: usize,
}

#[derive(Debug, Clone)]
enum Expr {
  Alternation(Vec<Vec<Quantified>>),
}

#[derive(Debug, Clone)]
struct Quantified {
  atom: Atom,
  min: usize,
  max: Option<usize>,
  greedy: bool,
}

#[derive(Debug, Clone)]
enum Atom {
  AnyExceptNewline,
  Literal(char),
  Class { negated: bool, items: Vec<ClassItem> },
  Shorthand(ShorthandKind),
  AnchorStart,
  AnchorEnd,
  WordBoundary { negated: bool },
  Group { expr: Box<Expr>, capture_idx: Option<usize> },
  Lookahead { expr: Box<Expr>, positive: bool },
}

#[derive(Debug, Clone)]
enum ClassItem {
  Single(char),
  Range(char, char),
  Shorthand(ShorthandKind),
}

#[derive(Debug, Clone, Copy)]
enum ShorthandKind {
  Digit,
  NotDigit,
  Word,
  NotWord,
  Space,
  NotSpace,
}

impl ShorthandKind {
  fn matches(self, ch: char) -> bool {
    match self {
      Self::Digit => ch.is_ascii_digit(),
      Self::NotDigit => !ch.is_ascii_digit(),
      Self::Word => ch.is_ascii_alphanumeric() || ch == '_',
      Self::NotWord => !(ch.is_ascii_alphanumeric() || ch == '_'),
      Self::Space => ch.is_whitespace(),
      Self::NotSpace => !ch.is_whitespace(),
    }
  }
}

struct RegexParser {
  chars: Vec<char>,
  pos: usize,
  next_capture: usize,
}

impl BacktrackRegex {
  pub fn compile(pattern: &str) -> Result<Self, String> {
    let mut parser = RegexParser {
      chars: pattern.chars().collect(),
      pos: 0,
      next_capture: 1,
    };
    let root = parser.parse_expr(false)?;
    if parser.pos != parser.chars.len() {
      return Err(format!("Unexpected character in regex '{pattern}' at position {}", parser.pos));
    }
    Ok(Self {
      root,
      capture_count: parser.next_capture,
    })
  }

  pub fn is_match(&self, haystack: &str) -> bool {
    let chars: Vec<char> = haystack.chars().collect();
    for start in 0..=chars.len() {
      let mut caps = vec![None; self.capture_count];
      if match_expr(&self.root, &chars, start, &mut caps).is_some() {
        return true;
      }
    }
    false
  }

  pub fn capture_first<'a>(&self, haystack: &'a str) -> Option<&'a str> {
    let char_offsets: Vec<(usize, char)> = haystack.char_indices().collect();
    let chars: Vec<char> = char_offsets.iter().map(|(_, c)| *c).collect();
    let to_byte = |char_idx: usize| -> usize {
      if char_idx >= char_offsets.len() {
        haystack.len()
      } else {
        char_offsets[char_idx].0
      }
    };

    for start in 0..=chars.len() {
      let mut caps = vec![None; self.capture_count];
      if match_expr(&self.root, &chars, start, &mut caps).is_some() {
        if let Some(Some((c_start, c_end))) = caps.get(1) {
          return Some(&haystack[to_byte(*c_start)..to_byte(*c_end)]);
        }
        return None;
      }
    }
    None
  }
}

impl RegexParser {
  fn peek(&self) -> Option<char> {
    self.chars.get(self.pos).copied()
  }

  fn next_char(&mut self) -> Option<char> {
    let ch = self.peek()?;
    self.pos += 1;
    Some(ch)
  }

  fn parse_expr(&mut self, in_group: bool) -> Result<Expr, String> {
    let mut branches = Vec::new();
    loop {
      let branch = self.parse_sequence(in_group)?;
      branches.push(branch);
      if self.peek() == Some('|') {
        self.pos += 1;
      } else {
        break;
      }
    }
    Ok(Expr::Alternation(branches))
  }

  fn parse_sequence(&mut self, in_group: bool) -> Result<Vec<Quantified>, String> {
    let mut seq = Vec::new();
    while let Some(ch) = self.peek() {
      if ch == '|' || (in_group && ch == ')') {
        break;
      }
      if ch == ')' {
        return Err("Unmatched ')' in pattern".to_string());
      }
      let atom = self.parse_atom()?;
      let (min, max, greedy) = self.parse_quantifier()?;
      seq.push(Quantified {
        atom,
        min,
        max,
        greedy,
      });
    }
    Ok(seq)
  }

  fn parse_atom(&mut self) -> Result<Atom, String> {
    let ch = self
      .next_char()
      .ok_or_else(|| "Unexpected end of pattern".to_string())?;
    match ch {
      '.' => Ok(Atom::AnyExceptNewline),
      '^' => Ok(Atom::AnchorStart),
      '$' => Ok(Atom::AnchorEnd),
      '[' => self.parse_class(),
      '(' => self.parse_group(),
      '\\' => self.parse_escape(),
      other => Ok(Atom::Literal(other)),
    }
  }

  fn parse_escape(&mut self) -> Result<Atom, String> {
    let esc = self
      .next_char()
      .ok_or_else(|| "Trailing backslash in pattern".to_string())?;
    Ok(match esc {
      'd' => Atom::Shorthand(ShorthandKind::Digit),
      'D' => Atom::Shorthand(ShorthandKind::NotDigit),
      'w' => Atom::Shorthand(ShorthandKind::Word),
      'W' => Atom::Shorthand(ShorthandKind::NotWord),
      's' => Atom::Shorthand(ShorthandKind::Space),
      'S' => Atom::Shorthand(ShorthandKind::NotSpace),
      'b' => Atom::WordBoundary { negated: false },
      'B' => Atom::WordBoundary { negated: true },
      'n' => Atom::Literal('\n'),
      'r' => Atom::Literal('\r'),
      't' => Atom::Literal('\t'),
      other => Atom::Literal(other),
    })
  }

  fn parse_class(&mut self) -> Result<Atom, String> {
    let mut negated = false;
    if self.peek() == Some('^') {
      negated = true;
      self.pos += 1;
    }
    let mut items = Vec::new();
    let mut first = true;
    while let Some(ch) = self.next_char() {
      if ch == ']' && !first {
        return Ok(Atom::Class { negated, items });
      }
      first = false;
      let start_item = if ch == '\\' {
        let esc = self
          .next_char()
          .ok_or_else(|| "Unclosed escape in character class".to_string())?;
        match esc {
          'd' => ClassItem::Shorthand(ShorthandKind::Digit),
          'D' => ClassItem::Shorthand(ShorthandKind::NotDigit),
          'w' => ClassItem::Shorthand(ShorthandKind::Word),
          'W' => ClassItem::Shorthand(ShorthandKind::NotWord),
          's' => ClassItem::Shorthand(ShorthandKind::Space),
          'S' => ClassItem::Shorthand(ShorthandKind::NotSpace),
          'n' => ClassItem::Single('\n'),
          'r' => ClassItem::Single('\r'),
          't' => ClassItem::Single('\t'),
          other => ClassItem::Single(other),
        }
      } else {
        ClassItem::Single(ch)
      };

      if let ClassItem::Single(start_ch) = start_item {
        if self.peek() == Some('-') && self.chars.get(self.pos + 1).is_some_and(|&next| next != ']')
        {
          self.pos += 1; // consume '-'
          let raw_end = self
            .next_char()
            .ok_or_else(|| "Unclosed range in character class".to_string())?;
          let end_ch = if raw_end == '\\' {
            self
              .next_char()
              .ok_or_else(|| "Trailing escape in character class range".to_string())?
          } else {
            raw_end
          };
          items.push(ClassItem::Range(start_ch, end_ch));
          continue;
        }
      }
      items.push(start_item);
    }
    Err("Unclosed character class '['".to_string())
  }

  fn parse_group(&mut self) -> Result<Atom, String> {
    if self.peek() == Some('?') {
      self.pos += 1;
      let kind = self
        .next_char()
        .ok_or_else(|| "Incomplete group modifier '(?'".to_string())?;
      match kind {
        ':' => {
          let expr = self.parse_expr(true)?;
          self.expect_close_paren()?;
          Ok(Atom::Group {
            expr: Box::new(expr),
            capture_idx: None,
          })
        }
        '=' => {
          let expr = self.parse_expr(true)?;
          self.expect_close_paren()?;
          Ok(Atom::Lookahead {
            expr: Box::new(expr),
            positive: true,
          })
        }
        '!' => {
          let expr = self.parse_expr(true)?;
          self.expect_close_paren()?;
          Ok(Atom::Lookahead {
            expr: Box::new(expr),
            positive: false,
          })
        }
        other => Err(format!("Unsupported regex group modifier '(?{other}'")),
      }
    } else {
      let cap_idx = self.next_capture;
      self.next_capture += 1;
      let expr = self.parse_expr(true)?;
      self.expect_close_paren()?;
      Ok(Atom::Group {
        expr: Box::new(expr),
        capture_idx: Some(cap_idx),
      })
    }
  }

  fn expect_close_paren(&mut self) -> Result<(), String> {
    if self.next_char() == Some(')') {
      Ok(())
    } else {
      Err("Unclosed '(' in regex pattern".to_string())
    }
  }

  fn parse_quantifier(&mut self) -> Result<(usize, Option<usize>, bool), String> {
    let Some(ch) = self.peek() else {
      return Ok((1, Some(1), true));
    };
    let (min, max) = match ch {
      '*' => {
        self.pos += 1;
        (0, None)
      }
      '+' => {
        self.pos += 1;
        (1, None)
      }
      '?' => {
        self.pos += 1;
        (0, Some(1))
      }
      '{' => {
        let saved = self.pos;
        self.pos += 1;
        if let Some((lo, hi)) = self.try_parse_braced_bounds() {
          (lo, hi)
        } else {
          self.pos = saved;
          return Ok((1, Some(1), true));
        }
      }
      _ => return Ok((1, Some(1), true)),
    };

    let mut greedy = true;
    if self.peek() == Some('?') {
      self.pos += 1;
      greedy = false;
    }
    Ok((min, max, greedy))
  }

  fn try_parse_braced_bounds(&mut self) -> Option<(usize, Option<usize>)> {
    let lo = self.read_number()?;
    match self.next_char()? {
      '}' => Some((lo, Some(lo))),
      ',' => {
        if self.peek() == Some('}') {
          self.pos += 1;
          Some((lo, None))
        } else {
          let hi = self.read_number()?;
          if self.next_char() == Some('}') && hi >= lo {
            Some((lo, Some(hi)))
          } else {
            None
          }
        }
      }
      _ => None,
    }
  }

  fn read_number(&mut self) -> Option<usize> {
    let start = self.pos;
    let mut val: usize = 0;
    while let Some(d) = self.peek().and_then(|c| c.to_digit(10)) {
      self.pos += 1;
      val = val.saturating_mul(10).saturating_add(d as usize);
    }
    if self.pos > start {
      Some(val)
    } else {
      None
    }
  }
}

type Captures = Vec<Option<(usize, usize)>>;

fn match_expr(expr: &Expr, chars: &[char], idx: usize, caps: &mut Captures) -> Option<usize> {
  let Expr::Alternation(branches) = expr;
  for branch in branches {
    let mut branch_caps = caps.clone();
    if let Some(end_idx) = match_seq(branch, chars, idx, &mut branch_caps) {
      *caps = branch_caps;
      return Some(end_idx);
    }
  }
  None
}

fn match_seq(seq: &[Quantified], chars: &[char], idx: usize, caps: &mut Captures) -> Option<usize> {
  let Some((first, rest)) = seq.split_first() else {
    return Some(idx);
  };

  if first.min == 1 && first.max == Some(1) {
    let mut step_caps = caps.clone();
    let next_idx = match_atom(&first.atom, chars, idx, &mut step_caps)?;
    if let Some(final_idx) = match_seq(rest, chars, next_idx, &mut step_caps) {
      *caps = step_caps;
      return Some(final_idx);
    }
    return None;
  }

  // Collect reachable positions after `k` repetitions of `first.atom`
  let mut states: Vec<(usize, Captures)> = Vec::new();
  let mut cur_idx = idx;
  let mut cur_caps = caps.clone();
  let mut count = 0usize;

  if first.min == 0 {
    states.push((cur_idx, cur_caps.clone()));
  }

  loop {
    if let Some(max) = first.max {
      if count >= max {
        break;
      }
    }
    let mut next_caps = cur_caps.clone();
    let Some(next_idx) = match_atom(&first.atom, chars, cur_idx, &mut next_caps) else {
      break;
    };
    count += 1;
    // Prevent infinite zero-width loops on `*` or `+`
    let zero_progress = next_idx == cur_idx;
    cur_idx = next_idx;
    cur_caps = next_caps;
    if count >= first.min {
      states.push((cur_idx, cur_caps.clone()));
    }
    if zero_progress && count >= first.min {
      break;
    }
  }

  if first.greedy {
    for (candidate_idx, mut candidate_caps) in states.into_iter().rev() {
      if let Some(final_idx) = match_seq(rest, chars, candidate_idx, &mut candidate_caps) {
        *caps = candidate_caps;
        return Some(final_idx);
      }
    }
  } else {
    for (candidate_idx, mut candidate_caps) in states {
      if let Some(final_idx) = match_seq(rest, chars, candidate_idx, &mut candidate_caps) {
        *caps = candidate_caps;
        return Some(final_idx);
      }
    }
  }

  None
}

fn match_atom(atom: &Atom, chars: &[char], idx: usize, caps: &mut Captures) -> Option<usize> {
  match atom {
    Atom::AnyExceptNewline => {
      let &ch = chars.get(idx)?;
      if ch != '\n' {
        Some(idx + 1)
      } else {
        None
      }
    }
    Atom::Literal(expected) => {
      if chars.get(idx) == Some(expected) {
        Some(idx + 1)
      } else {
        None
      }
    }
    Atom::Shorthand(kind) => {
      let &ch = chars.get(idx)?;
      if kind.matches(ch) {
        Some(idx + 1)
      } else {
        None
      }
    }
    Atom::Class { negated, items } => {
      let &ch = chars.get(idx)?;
      let matched = items.iter().any(|item| match item {
        ClassItem::Single(c) => ch == *c,
        ClassItem::Range(lo, hi) => ch >= *lo && ch <= *hi,
        ClassItem::Shorthand(s) => s.matches(ch),
      });
      if matched != *negated {
        Some(idx + 1)
      } else {
        None
      }
    }
    Atom::AnchorStart => {
      if idx == 0 {
        Some(idx)
      } else {
        None
      }
    }
    Atom::AnchorEnd => {
      if idx == chars.len() {
        Some(idx)
      } else {
        None
      }
    }
    Atom::WordBoundary { negated } => {
      let prev_word = idx > 0 && ShorthandKind::Word.matches(chars[idx - 1]);
      let next_word = idx < chars.len() && ShorthandKind::Word.matches(chars[idx]);
      let is_boundary = prev_word != next_word;
      if is_boundary != *negated {
        Some(idx)
      } else {
        None
      }
    }
    Atom::Group { expr, capture_idx } => {
      let end_idx = match_expr(expr, chars, idx, caps)?;
      if let Some(slot) = capture_idx {
        if let Some(entry) = caps.get_mut(*slot) {
          *entry = Some((idx, end_idx));
        }
      }
      Some(end_idx)
    }
    Atom::Lookahead { expr, positive } => {
      let mut probe_caps = caps.clone();
      let succeeded = match_expr(expr, chars, idx, &mut probe_caps).is_some();
      if succeeded == *positive {
        if *positive {
          *caps = probe_caps;
        }
        Some(idx)
      } else {
        None
      }
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn supports_negative_lookahead_patterns_from_workspace_tests() {
    let graphql_excl = PatternMatcher::new(r"^(?!.*\/graphql\/).*$").unwrap();
    assert!(graphql_excl.is_match("src/components/List.vue"));
    assert!(!graphql_excl.is_match("src/graphql/client.ts"));

    let impl_files =
      PatternMatcher::new(r"^(?!.*(types|index|testUtils|dto)\.ts$).*\.ts$").unwrap();
    assert!(impl_files.is_match("src/classes/locateClasses.ts"));
    assert!(!impl_files.is_match("src/classes/types.ts"));
    assert!(!impl_files.is_match("src/index.ts"));
    assert!(!impl_files.is_match("src/dto.ts"));
  }
}
