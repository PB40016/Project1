use std::env;
use std::fs;
//use std::path::Path;

pub trait Compiler {
    fn compile(&mut self, source: &str);
    fn next_token(&mut self) -> String;
    fn parse(&mut self);
    fn current_token(&self) -> String;
    fn set_current_token(&mut self, tok: String);
}

//different parts of the syntax
pub trait SyntaxAnalyzer {
    fn parse_lolcode(&mut self);
    fn parse_head(&mut self);
    fn parse_title(&mut self);
    fn parse_comment(&mut self);
    fn parse_body(&mut self);
    fn parse_paragraph(&mut self);
    fn parse_inner_paragraph(&mut self);
    fn parse_inner_text(&mut self);
    fn parse_variable_define(&mut self);
    fn parse_variable_use(&mut self);
    fn parse_bold(&mut self);
    fn parse_italics(&mut self);
    fn parse_list(&mut self);
    fn parse_list_items(&mut self);
    fn parse_inner_list(&mut self);
    fn parse_link(&mut self);
    fn parse_newline(&mut self);
    fn parse_text(&mut self);
}

//what each part includes in its vocabulary
pub struct LexicalAnalyzerImpl {
    input: Vec<char>,
    position: usize,
    current_build: String,
    pub tokens: Vec<String>,
    pub file_begin: Vec<String>,
    pub file_end: Vec<String>,
    pub comment_begin: Vec<String>,
    pub comment_end: Vec<String>,
    pub head_begin: Vec<String>,
    pub head_end: Vec<String>,
    pub title_begin: Vec<String>,
    pub title_end: Vec<String>,
    pub paragraph_begin: Vec<String>,
    pub paragraph_end: Vec<String>,
    pub bold_begin: Vec<String>,
    pub bold_end: Vec<String>,
    pub italics_begin: Vec<String>,
    pub italics_end: Vec<String>,
    pub list_begin: Vec<String>,
    pub list_end: Vec<String>,
    pub list_item_begin: Vec<String>,
    pub list_item_end: Vec<String>,
    pub break_line: Vec<String>,
    pub link_begin: Vec<String>,
    pub link_end: Vec<String>,
}

//what each part includes in its vocabulary
impl LexicalAnalyzerImpl {
    pub fn new(source: &str) -> Self {
        Self {
            input: source.chars().collect(),
            position: 0,
            current_build: String::new(),
            tokens: Vec::new(),
            file_begin: vec!["#HAI".into(), "#hai".into()],
            file_end: vec!["#KBYE".into(), "#kbye".into()],
            comment_begin: vec!["#OBTW".into(), "#obtw".into()],
            comment_end: vec!["#TLDR".into(), "#tldr".into()],
            head_begin: vec!["#MAEK".into(), "#maek".into()],
            head_end: vec!["#MKAY".into(), "#mkay".into()],
            title_begin: vec!["#GIMMEH".into(), "#gimmeh".into()],
            title_end: vec!["#OIC".into(), "#oic".into()],
            paragraph_begin: vec!["#MAEK".into(), "#maek".into()],
            paragraph_end: vec!["#MKAY".into(), "#mkay".into()],
            bold_begin: vec!["#GIMMEH".into(), "#gimmeh".into()],
            bold_end: vec!["#OIC".into(), "#oic".into()],
            italics_begin: vec!["#GIMMEH".into(), "#gimmeh".into()],
            italics_end: vec!["#OIC".into(), "#oic".into()],
            list_begin: vec!["#MAEK".into(), "#maek".into()],
            list_end: vec!["#MKAY".into(), "#mkay".into()],
            list_item_begin: vec!["#GIMMEH".into(), "#gimmeh".into()],
            list_item_end: vec!["#OIC".into(), "#oic".into()],
            break_line: vec!["#NEWLINE".into(), "#newline".into()],
            link_begin: vec!["#GIMMEH".into(), "#gimmeh".into()],
            link_end: vec!["#OIC".into(), "#oic".into()],
        }
    }

    pub fn get_char(&mut self) -> char {
        if self.position < self.input.len() {
            let c = self.input[self.position];
            self.position += 1;
            c
        } else {
            '\0'
        }
    }

    pub fn add_char(&mut self, c: char) {
        self.current_build.push(c);
    }

    //lookup to see if it matches
    pub fn lookup(&self, s: &str) -> bool {
        self.file_begin.iter().any(|a| a == s)
            || self.file_end.iter().any(|b| b == s)
            || self.comment_begin.iter().any(|c| c == s)
            || self.comment_end.iter().any(|d| d == s)
            || self.head_begin.iter().any(|e| e == s)
            || self.head_end.iter().any(|f| f == s)
            || self.title_begin.iter().any(|g| g == s)
            || self.title_end.iter().any(|h| h == s)
            || self.paragraph_begin.iter().any(|i| i == s)
            || self.paragraph_end.iter().any(|j| j == s)
            || self.bold_begin.iter().any(|k| k == s)
            || self.bold_end.iter().any(|l| l == s)
            || self.italics_begin.iter().any(|m| m == s)
            || self.italics_end.iter().any(|n| n == s)
            || self.list_begin.iter().any(|o| o == s)
            || self.list_end.iter().any(|p| p == s)
            || self.list_item_begin.iter().any(|q| q == s)
            || self.list_item_end.iter().any(|r| r == s)
            || self.break_line.iter().any(|t| t == s)
            || self.link_begin.iter().any(|u| u == s)
            || self.link_end.iter().any(|v| v == s)
    }

    pub fn tokenize(&mut self) {
        loop {
            let c = self.get_char();
            if c == '\0' {
                break;
            }
            if c.is_whitespace() {
                if !self.current_build.is_empty() {
                    self.tokens.push(std::mem::take(&mut self.current_build));
                }
            } else {
                self.add_char(c);
            }
        }
        if !self.current_build.is_empty() {
            self.tokens.push(std::mem::take(&mut self.current_build));
        }
        self.tokens.reverse();
    }
}

pub struct LolspeakCompiler {
    lexer: LexicalAnalyzerImpl,
    current_tok: String,
}

impl LolspeakCompiler {
    pub fn new() -> Self {
        Self {
            lexer: LexicalAnalyzerImpl::new(""),
            current_tok: String::new(),
        }
    }

    fn start(&mut self) {
        let candidate = self.lexer.tokens.pop().unwrap_or_default();
        if self.lexer.lookup(&candidate) {
            self.current_tok = candidate;
        } else if !candidate.is_empty() {
            eprintln!("Lexical error: '{}' is not a recognized token.", candidate);
            std::process::exit(1);
        } else {
            eprintln!("User error: The provided sentence is empty.");
            std::process::exit(1);
        }
    }

    #[inline]
    fn is_file_begin(&self, s: &str) -> bool {
        self.lexer.file_begin.iter().any(|a| a == s)
    }
    #[inline]
    fn is_file_end(&self, s: &str) -> bool {
        self.lexer.file_end.iter().any(|b| b == s)
    }
    #[inline]
    fn is_comment_begin(&self, s: &str) -> bool {
        self.lexer.comment_begin.iter().any(|c| c == s)
    }
    #[inline]
    fn is_comment_end(&self, s: &str) -> bool {
        self.lexer.comment_end.iter().any(|d| d == s)
    }
    #[inline]
    fn is_head_begin(&self, s: &str) -> bool {
        self.lexer.head_begin.iter().any(|e| e == s)
    }
    #[inline]
    fn is_head_end(&self, s: &str) -> bool {
        self.lexer.head_end.iter().any(|f| f == s)
    }
    #[inline]
    fn is_title_begin(&self, s: &str) -> bool {
        self.lexer.title_begin.iter().any(|g| g == s)
    }
    #[inline]
    fn is_title_end(&self, s: &str) -> bool {
        self.lexer.title_end.iter().any(|h| h == s)
    }
    #[inline]
    fn is_paragraph_begin(&self, s: &str) -> bool {
        self.lexer.paragraph_begin.iter().any(|i| i == s)
    }
    #[inline]
    fn is_paragraph_end(&self, s: &str) -> bool {
        self.lexer.paragraph_end.iter().any(|j| j == s)
    }
    #[inline]
    fn is_bold_begin(&self, s: &str) -> bool {
        self.lexer.bold_begin.iter().any(|k| k == s)
    }
    #[inline]
    fn is_bold_end(&self, s: &str) -> bool {
        self.lexer.bold_end.iter().any(|l| l == s)
    }
    #[inline]
    fn is_italics_begin(&self, s: &str) -> bool {
        self.lexer.italics_begin.iter().any(|m| m == s)
    }
    #[inline]
    fn is_italics_end(&self, s: &str) -> bool {
        self.lexer.italics_end.iter().any(|n| n == s)
    }
    #[inline]
    fn is_list_begin(&self, s: &str) -> bool {
        self.lexer.list_begin.iter().any(|o| o == s)
    }
    #[inline]
    fn is_list_end(&self, s: &str) -> bool {
        self.lexer.list_end.iter().any(|p| p == s)
    }
    #[inline]
    fn is_list_item_begin(&self, s: &str) -> bool {
        self.lexer.list_item_begin.iter().any(|q| q == s)
    }
    #[inline]
    fn is_list_item_end(&self, s: &str) -> bool {
        self.lexer.list_item_end.iter().any(|r| r == s)
    }
    #[inline]
    fn is_break_line(&self, s: &str) -> bool {
        self.lexer.break_line.iter().any(|t| t == s)
    }
    #[inline]
    fn is_link_begin(&self, s: &str) -> bool {
        self.lexer.link_begin.iter().any(|u| u == s)
    }
    #[inline]
    fn is_link_end(&self, s: &str) -> bool {
        self.lexer.link_end.iter().any(|v| v == s)
    }
//error messages if input file does not match syntax
    fn match_file_begin(&mut self) {
        if self.is_file_begin(&self.current_tok.clone()) {
            let _ = self.next_token();
        } else {
            eprintln!(
                "Syntax error: '{}' was found when a file_begin (#HAI, #hai) was expected.",
                self.current_tok
            );
            std::process::exit(1);
        }
    }
    fn match_file_end(&mut self) {
        if self.is_file_end(&self.current_tok.clone()) {
            let _ = self.next_token();
        } else {
            eprintln!(
                "Syntax error: '{}' was found when a file_end (#KBYE, #kbye) was expected.",
                self.current_tok
            );
            std::process::exit(1);
        }
    }
    fn match_comment_begin(&mut self) {
        if self.is_comment_begin(&self.current_tok.clone()) {
            let _ = self.next_token();
        } else {
            eprintln!(
                "Syntax error: '{}' was found when a comment_begin (#OBTW, #obtw) was expected.",
                self.current_tok
            );
            std::process::exit(1);
        }
    }
    fn match_comment_end(&mut self) {
        if self.is_comment_end(&self.current_tok.clone()) {
            let _ = self.next_token();
        } else {
            eprintln!(
                "Syntax error: '{}' was found when a comment_end (#TLDR, #tldr) was expected.",
                self.current_tok
            );
            std::process::exit(1);
        }
    }
    fn match_head_begin(&mut self) {
        if self.is_head_begin(&self.current_tok.clone()) {
            let _ = self.next_token();
        } else {
            eprintln!(
                "Syntax error: '{}' was found when a head_begin was expected.",
                self.current_tok
            );
            std::process::exit(1);
        }
    }
    fn match_head_end(&mut self) {
        if self.is_head_end(&self.current_tok.clone()) {
            let _ = self.next_token();
        } else {
            eprintln!(
                "Syntax error: '{}' was found when a head_end (#MKAY, #mkay) was expected.",
                self.current_tok
            );
            std::process::exit(1);
        }
    }
    fn match_title_begin(&mut self) {
        if self.is_title_begin(&self.current_tok.clone()) {
            let _ = self.next_token();
        } else {
            eprintln!(
                "Syntax error: '{}' was found when a title_begin was expected.",
                self.current_tok
            );
            std::process::exit(1);
        }
    }
    fn match_title_end(&mut self) {
        if self.is_title_end(&self.current_tok.clone()) {
            let _ = self.next_token();
        } else {
            eprintln!(
                "Syntax error: '{}' was found when a title_end (#OIC, #oic) was expected.",
                self.current_tok
            );
            std::process::exit(1);
        }
    }
    fn match_paragraph_begin(&mut self) {
        if self.is_paragraph_begin(&self.current_tok.clone()) {
            let _ = self.next_token();
        } else {
            eprintln!(
                "Syntax error: '{}' was found when a paragraph_begin was expected.",
                self.current_tok
            );
            std::process::exit(1);
        }
    }
    fn match_paragraph_end(&mut self) {
        if self.is_paragraph_end(&self.current_tok.clone()) {
            let _ = self.next_token();
        } else {
            eprintln!(
                "Syntax error: '{}' was found when a paragraph_end (#MKAY, #mkay) was expected.",
                self.current_tok
            );
            std::process::exit(1);
        }
    }
    fn match_bold_begin(&mut self) {
        if self.is_bold_begin(&self.current_tok.clone()) {
            let _ = self.next_token();
        } else {
            eprintln!(
                "Syntax error: '{}' was found when a bold_begin was expected.",
                self.current_tok
            );
            std::process::exit(1);
        }
    }
    fn match_bold_end(&mut self) {
        if self.is_bold_end(&self.current_tok.clone()) {
            let _ = self.next_token();
        } else {
            eprintln!(
                "Syntax error: '{}' was found when a bold_end (#OIC, #oic) was expected.",
                self.current_tok
            );
            std::process::exit(1);
        }
    }
    fn match_italics_begin(&mut self) {
        if self.is_italics_begin(&self.current_tok.clone()) {
            let _ = self.next_token();
        } else {
            eprintln!(
                "Syntax error: '{}' was found when an italics_begin was expected.",
                self.current_tok
            );
            std::process::exit(1);
        }
    }
    fn match_italics_end(&mut self) {
        if self.is_italics_end(&self.current_tok.clone()) {
            let _ = self.next_token();
        } else {
            eprintln!(
                "Syntax error: '{}' was found when an italics_end (#OIC, #oic) was expected.",
                self.current_tok
            );
            std::process::exit(1);
        }
    }
    fn match_list_begin(&mut self) {
        if self.is_list_begin(&self.current_tok.clone()) {
            let _ = self.next_token();
        } else {
            eprintln!(
                "Syntax error: '{}' was found when a list_begin was expected.",
                self.current_tok
            );
            std::process::exit(1);
        }
    }
    fn match_list_end(&mut self) {
        if self.is_list_end(&self.current_tok.clone()) {
            let _ = self.next_token();
        } else {
            eprintln!(
                "Syntax error: '{}' was found when a list_end (#MKAY, #mkay) was expected.",
                self.current_tok
            );
            std::process::exit(1);
        }
    }
    fn match_list_item_begin(&mut self) {
        if self.is_list_item_begin(&self.current_tok.clone()) {
            let _ = self.next_token();
        } else {
            eprintln!(
                "Syntax error: '{}' was found when a list_item_begin was expected.",
                self.current_tok
            );
            std::process::exit(1);
        }
    }
    fn match_list_item_end(&mut self) {
        if self.is_list_item_end(&self.current_tok.clone()) {
            let _ = self.next_token();
        } else {
            eprintln!(
                "Syntax error: '{}' was found when a list_item_end (#OIC, #oic) was expected.",
                self.current_tok
            );
            std::process::exit(1);
        }
    }
    fn match_break_line(&mut self) {
        if self.is_break_line(&self.current_tok.clone()) {
            let _ = self.next_token();
        } else {
            eprintln!(
                "Syntax error: '{}' was found when a break_line (#NEWLINE, #newline) was expected.",
                self.current_tok
            );
            std::process::exit(1);
        }
    }
    fn match_link_begin(&mut self) {
        if self.is_link_begin(&self.current_tok.clone()) {
            let _ = self.next_token();
        } else {
            eprintln!(
                "Syntax error: '{}' was found when a link_begin was expected.",
                self.current_tok
            );
            std::process::exit(1);
        }
    }
    fn match_link_end(&mut self) {
        if self.is_link_end(&self.current_tok.clone()) {
            let _ = self.next_token();
        } else {
            eprintln!(
                "Syntax error: '{}' was found when a link_end (#OIC, #oic) was expected.",
                self.current_tok
            );
            std::process::exit(1);
        }
    }

    fn lolspeak(&mut self) {
        self.file_begin();
        self.compiler.output_html.push_str("<html>\n");
        self.compiler.output_html.push_str("\n</html>");
    }
}

impl Compiler for LolspeakCompiler {
    fn compile(&mut self, source: &str) {
        self.lexer = LexicalAnalyzerImpl::new(source);
        self.lexer.tokenize();
        self.start();
    }

    fn next_token(&mut self) -> String {
        let candidate = self.lexer.tokens.pop().unwrap_or_default();
        if self.lexer.lookup(&candidate) {
            self.current_tok = candidate.clone();
            candidate
        } else if candidate.is_empty() {
            self.current_tok.clear();
            String::new()
        } else {
            eprintln!("Lexical error: '{}' is not a recognized token.", candidate);
            std::process::exit(1);
        }
    }

    fn parse(&mut self) {
        self.lolspeak();
        if !self.lexer.tokens.is_empty() || !self.current_tok.is_empty() {
            eprintln!("Syntax error: Additional tokens found after the sentence.");
            std::process::exit(1);
        }
    }

    fn current_token(&self) -> String {
        self.current_tok.clone()
    }
    fn set_current_token(&mut self, tok: String) {
        self.current_tok = tok;
    }
}
//create instances
fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: {} <input_file>", args[0]);
        std::process::exit(1);
    }

    let filename = &args[1];
    let sentence = fs::read_to_string(filename).unwrap_or_else(|err| {
        eprintln!("Error reading file '{}': {}", filename, err);
        std::process::exit(1);
    });

    let mut compiler = LolspeakCompiler::new();
    compiler.compile(&sentence);
    compiler.parse();

    println!(
        "The sentence '{}' follows the lolspeak grammar!",
        sentence.trim()
    );
}