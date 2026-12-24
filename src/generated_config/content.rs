//! Generated ABI-v1 content, usage, help-text, error, and string configuration.

use super::{
    Align, BoxKind, ColorTheme, ConfigError, ConfigErrorCode, FormatTheme, Ledger, Padding, Patch,
    StyleSpec, TemplateSpec, TextMarkup, ThemePreset, MAX_TEXT_BYTES,
};
use serde::Serialize;

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct UsageLedger {
    pub style: Ledger<StyleSpec>,
    pub command_style: Ledger<StyleSpec>,
    pub padding: Ledger<Padding>,
    pub padding_style: Ledger<StyleSpec>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct UsagePatch {
    pub style: Patch<StyleSpec>,
    pub command_style: Patch<StyleSpec>,
    pub padding: Patch<Padding>,
    pub padding_style: Patch<StyleSpec>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct HeaderTextLedger {
    pub content: Ledger<String>,
    pub style: Ledger<StyleSpec>,
    pub padding: Ledger<Padding>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct HeaderTextPatch {
    pub content: Patch<String>,
    pub style: Patch<StyleSpec>,
    pub padding: Patch<Padding>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct EpilogTextLedger {
    pub style: Ledger<StyleSpec>,
    pub padding: Ledger<Padding>,
    pub padding_style: Ledger<StyleSpec>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct EpilogTextPatch {
    pub style: Patch<StyleSpec>,
    pub padding: Patch<Padding>,
    pub padding_style: Patch<StyleSpec>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct FooterTextLedger {
    pub content: Ledger<String>,
    pub style: Ledger<StyleSpec>,
    pub padding: Ledger<Padding>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct FooterTextPatch {
    pub content: Patch<String>,
    pub style: Patch<StyleSpec>,
    pub padding: Patch<Padding>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct TextLedger {
    pub header: HeaderTextLedger,
    pub epilog: EpilogTextLedger,
    pub footer: FooterTextLedger,
    pub markup: Ledger<TextMarkup>,
    pub emojis: Ledger<bool>,
    pub paragraph_linebreaks: Ledger<String>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct TextPatch {
    pub header: HeaderTextPatch,
    pub epilog: EpilogTextPatch,
    pub footer: FooterTextPatch,
    pub markup: Patch<TextMarkup>,
    pub emojis: Patch<bool>,
    pub paragraph_linebreaks: Patch<String>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct HelpTextLedger {
    pub first_line_style: Ledger<StyleSpec>,
    pub style: Ledger<StyleSpec>,
    pub alias_style: Ledger<StyleSpec>,
    pub padding: Ledger<Padding>,
    pub padding_style: Ledger<StyleSpec>,
    pub deprecated_padding: Ledger<Padding>,
    pub first_line_padding: Ledger<Padding>,
    pub deprecated_style: Ledger<StyleSpec>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct HelpTextPatch {
    pub first_line_style: Patch<StyleSpec>,
    pub style: Patch<StyleSpec>,
    pub alias_style: Patch<StyleSpec>,
    pub padding: Patch<Padding>,
    pub padding_style: Patch<StyleSpec>,
    pub deprecated_padding: Patch<Padding>,
    pub first_line_padding: Patch<Padding>,
    pub deprecated_style: Patch<StyleSpec>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ErrorPanelLedger {
    pub border_style: Ledger<StyleSpec>,
    pub box_kind: Ledger<BoxKind>,
    pub align: Ledger<Align>,
    pub padding: Ledger<Padding>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ErrorPanelPatch {
    pub border_style: Patch<StyleSpec>,
    pub box_kind: Patch<BoxKind>,
    pub align: Patch<Align>,
    pub padding: Patch<Padding>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ErrorsLedger {
    pub panel: ErrorPanelLedger,
    pub suggestion_style: Ledger<StyleSpec>,
    pub suggestion_command_style: Ledger<StyleSpec>,
    pub message_style: Ledger<StyleSpec>,
    pub aborted_style: Ledger<StyleSpec>,
    pub suggestion_padding: Ledger<Padding>,
    pub epilogue_padding: Ledger<Padding>,
    pub suggestion: Ledger<String>,
    pub epilogue: Ledger<String>,
    pub show_parameter_source: Ledger<bool>,
    pub parameter_source_template: Ledger<TemplateSpec>,
    pub aborted_text: Ledger<String>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ErrorsPatch {
    pub panel: ErrorPanelPatch,
    pub suggestion_style: Patch<StyleSpec>,
    pub suggestion_command_style: Patch<StyleSpec>,
    pub message_style: Patch<StyleSpec>,
    pub aborted_style: Patch<StyleSpec>,
    pub suggestion_padding: Patch<Padding>,
    pub epilogue_padding: Patch<Padding>,
    pub suggestion: Patch<String>,
    pub epilogue: Patch<String>,
    pub show_parameter_source: Patch<bool>,
    pub parameter_source_template: Patch<TemplateSpec>,
    pub aborted_text: Patch<String>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct StringsLedger {
    pub panel_title_template: Ledger<TemplateSpec>,
    pub deprecated: Ledger<String>,
    pub deprecated_reason_template: Ledger<TemplateSpec>,
    pub default_template: Ledger<TemplateSpec>,
    pub environment_template: Ledger<TemplateSpec>,
    pub required_marker: Ledger<String>,
    pub required_text: Ledger<String>,
    pub range_template: Ledger<TemplateSpec>,
    pub appended_metavar_template: Ledger<TemplateSpec>,
    pub appended_range_template: Ledger<TemplateSpec>,
    pub aliases_template: Ledger<TemplateSpec>,
    pub arguments_panel_title: Ledger<String>,
    pub options_panel_title: Ledger<String>,
    pub commands_panel_title: Ledger<String>,
    pub errors_panel_title: Ledger<String>,
    pub list_delimiter: Ledger<String>,
    pub option_delimiter: Ledger<String>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct StringsPatch {
    pub panel_title_template: Patch<TemplateSpec>,
    pub deprecated: Patch<String>,
    pub deprecated_reason_template: Patch<TemplateSpec>,
    pub default_template: Patch<TemplateSpec>,
    pub environment_template: Patch<TemplateSpec>,
    pub required_marker: Patch<String>,
    pub required_text: Patch<String>,
    pub range_template: Patch<TemplateSpec>,
    pub appended_metavar_template: Patch<TemplateSpec>,
    pub appended_range_template: Patch<TemplateSpec>,
    pub aliases_template: Patch<TemplateSpec>,
    pub arguments_panel_title: Patch<String>,
    pub options_panel_title: Patch<String>,
    pub commands_panel_title: Patch<String>,
    pub errors_panel_title: Patch<String>,
    pub list_delimiter: Patch<String>,
    pub option_delimiter: Patch<String>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct ResolvedUsageConfig {
    style: StyleSpec,
    command_style: StyleSpec,
    padding: Padding,
    padding_style: StyleSpec,
}

impl ResolvedUsageConfig {
    pub fn style(&self) -> &StyleSpec {
        &self.style
    }
    pub fn command_style(&self) -> &StyleSpec {
        &self.command_style
    }
    pub fn padding(&self) -> Padding {
        self.padding
    }
    pub fn padding_style(&self) -> &StyleSpec {
        &self.padding_style
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct ResolvedHeaderTextConfig {
    content: Option<String>,
    style: StyleSpec,
    padding: Padding,
}

impl ResolvedHeaderTextConfig {
    pub fn content(&self) -> Option<&str> {
        self.content.as_deref()
    }
    pub fn style(&self) -> &StyleSpec {
        &self.style
    }
    pub fn padding(&self) -> Padding {
        self.padding
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct ResolvedEpilogTextConfig {
    style: StyleSpec,
    padding: Padding,
    padding_style: StyleSpec,
}

impl ResolvedEpilogTextConfig {
    pub fn style(&self) -> &StyleSpec {
        &self.style
    }
    pub fn padding(&self) -> Padding {
        self.padding
    }
    pub fn padding_style(&self) -> &StyleSpec {
        &self.padding_style
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct ResolvedFooterTextConfig {
    content: Option<String>,
    style: StyleSpec,
    padding: Padding,
}

impl ResolvedFooterTextConfig {
    pub fn content(&self) -> Option<&str> {
        self.content.as_deref()
    }
    pub fn style(&self) -> &StyleSpec {
        &self.style
    }
    pub fn padding(&self) -> Padding {
        self.padding
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct ResolvedTextConfig {
    header: ResolvedHeaderTextConfig,
    epilog: ResolvedEpilogTextConfig,
    footer: ResolvedFooterTextConfig,
    markup: TextMarkup,
    emojis: Option<bool>,
    paragraph_linebreaks: Option<String>,
}

impl ResolvedTextConfig {
    pub fn header(&self) -> &ResolvedHeaderTextConfig {
        &self.header
    }
    pub fn epilog(&self) -> &ResolvedEpilogTextConfig {
        &self.epilog
    }
    pub fn footer(&self) -> &ResolvedFooterTextConfig {
        &self.footer
    }
    pub fn markup(&self) -> TextMarkup {
        self.markup
    }
    pub fn emojis(&self) -> Option<bool> {
        self.emojis
    }
    pub fn paragraph_linebreaks(&self) -> Option<&str> {
        self.paragraph_linebreaks.as_deref()
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct ResolvedHelpTextConfig {
    first_line_style: StyleSpec,
    style: StyleSpec,
    alias_style: Option<StyleSpec>,
    padding: Padding,
    padding_style: StyleSpec,
    deprecated_padding: Padding,
    first_line_padding: Padding,
    deprecated_style: StyleSpec,
}

impl ResolvedHelpTextConfig {
    pub fn first_line_style(&self) -> &StyleSpec {
        &self.first_line_style
    }
    pub fn style(&self) -> &StyleSpec {
        &self.style
    }
    pub fn alias_style(&self) -> Option<&StyleSpec> {
        self.alias_style.as_ref()
    }
    pub fn padding(&self) -> Padding {
        self.padding
    }
    pub fn padding_style(&self) -> &StyleSpec {
        &self.padding_style
    }
    pub fn deprecated_padding(&self) -> Padding {
        self.deprecated_padding
    }
    pub fn first_line_padding(&self) -> Padding {
        self.first_line_padding
    }
    pub fn deprecated_style(&self) -> &StyleSpec {
        &self.deprecated_style
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct ResolvedErrorPanelConfig {
    border_style: StyleSpec,
    #[serde(rename = "box")]
    box_kind: Option<BoxKind>,
    align: Align,
    padding: Padding,
}

impl ResolvedErrorPanelConfig {
    pub fn border_style(&self) -> &StyleSpec {
        &self.border_style
    }
    pub fn box_kind(&self) -> Option<BoxKind> {
        self.box_kind
    }
    pub fn align(&self) -> Align {
        self.align
    }
    pub fn padding(&self) -> Padding {
        self.padding
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct ResolvedErrorsConfig {
    panel: ResolvedErrorPanelConfig,
    suggestion_style: Option<StyleSpec>,
    suggestion_command_style: Option<StyleSpec>,
    message_style: StyleSpec,
    aborted_style: StyleSpec,
    suggestion_padding: Padding,
    epilogue_padding: Padding,
    suggestion: Option<String>,
    epilogue: Option<String>,
    show_parameter_source: bool,
    parameter_source_template: TemplateSpec,
    aborted_text: String,
}

impl ResolvedErrorsConfig {
    pub fn panel(&self) -> &ResolvedErrorPanelConfig {
        &self.panel
    }
    pub fn suggestion_style(&self) -> Option<&StyleSpec> {
        self.suggestion_style.as_ref()
    }
    pub fn suggestion_command_style(&self) -> Option<&StyleSpec> {
        self.suggestion_command_style.as_ref()
    }
    pub fn message_style(&self) -> &StyleSpec {
        &self.message_style
    }
    pub fn aborted_style(&self) -> &StyleSpec {
        &self.aborted_style
    }
    pub fn suggestion_padding(&self) -> Padding {
        self.suggestion_padding
    }
    pub fn epilogue_padding(&self) -> Padding {
        self.epilogue_padding
    }
    pub fn suggestion(&self) -> Option<&str> {
        self.suggestion.as_deref()
    }
    pub fn epilogue(&self) -> Option<&str> {
        self.epilogue.as_deref()
    }
    pub fn show_parameter_source(&self) -> bool {
        self.show_parameter_source
    }
    pub fn parameter_source_template(&self) -> &TemplateSpec {
        &self.parameter_source_template
    }
    pub fn aborted_text(&self) -> &str {
        &self.aborted_text
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct ResolvedStringsConfig {
    panel_title_template: TemplateSpec,
    deprecated: String,
    deprecated_reason_template: TemplateSpec,
    default_template: TemplateSpec,
    environment_template: TemplateSpec,
    required_marker: String,
    required_text: String,
    range_template: TemplateSpec,
    appended_metavar_template: TemplateSpec,
    appended_range_template: TemplateSpec,
    aliases_template: TemplateSpec,
    arguments_panel_title: String,
    options_panel_title: String,
    commands_panel_title: String,
    errors_panel_title: String,
    list_delimiter: String,
    option_delimiter: String,
}

macro_rules! string_getters {
    ($($name:ident : $ty:ty),+ $(,)?) => {$(
        pub fn $name(&self) -> &$ty { &self.$name }
    )+};
}

impl ResolvedStringsConfig {
    string_getters! {
        panel_title_template: TemplateSpec,
        deprecated: String,
        deprecated_reason_template: TemplateSpec,
        default_template: TemplateSpec,
        environment_template: TemplateSpec,
        required_marker: String,
        required_text: String,
        range_template: TemplateSpec,
        appended_metavar_template: TemplateSpec,
        appended_range_template: TemplateSpec,
        aliases_template: TemplateSpec,
        arguments_panel_title: String,
        options_panel_title: String,
        commands_panel_title: String,
        errors_panel_title: String,
        list_delimiter: String,
        option_delimiter: String,
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct ResolvedContentConfig {
    usage: ResolvedUsageConfig,
    text: ResolvedTextConfig,
    help_text: ResolvedHelpTextConfig,
    errors: ResolvedErrorsConfig,
    strings: ResolvedStringsConfig,
}

impl ResolvedContentConfig {
    pub fn usage(&self) -> &ResolvedUsageConfig {
        &self.usage
    }
    pub fn text(&self) -> &ResolvedTextConfig {
        &self.text
    }
    pub fn help_text(&self) -> &ResolvedHelpTextConfig {
        &self.help_text
    }
    pub fn errors(&self) -> &ResolvedErrorsConfig {
        &self.errors
    }
    pub fn strings(&self) -> &ResolvedStringsConfig {
        &self.strings
    }

    pub(crate) fn apply_to_legacy(&self, config: &mut crate::RichHelpConfig) {
        config.style_usage = self.usage.style.to_rich_style();
        config.style_usage_command = self.usage.command_style.to_rich_style();
        config.padding_usage = self.usage.padding.to_rich_padding();
        config.style_padding_usage = self.usage.padding_style.to_rich_style();

        config.header_text = self.text.header.content.clone();
        config.style_header_text = self.text.header.style.to_rich_style();
        config.padding_header_text = self.text.header.padding.to_rich_padding();
        config.style_epilog_text = self.text.epilog.style.to_rich_style();
        config.padding_epilog = self.text.epilog.padding.to_rich_padding();
        config.style_padding_epilog = self.text.epilog.padding_style.to_rich_style();
        config.footer_text = self.text.footer.content.clone();
        config.style_footer_text = self.text.footer.style.to_rich_style();
        config.padding_footer_text = self.text.footer.padding.to_rich_padding();
        config.text_markup = match self.text.markup {
            TextMarkup::Ansi => crate::TextMarkup::Ansi,
            TextMarkup::Rich => crate::TextMarkup::Rich,
            TextMarkup::Markdown => crate::TextMarkup::Markdown,
            TextMarkup::None => crate::TextMarkup::None,
        };
        config.text_emojis = self.text.emojis;
        config.text_paragraph_linebreaks = self.text.paragraph_linebreaks.clone();

        config.style_helptext_first_line = self.help_text.first_line_style.to_rich_style();
        config.style_helptext = self.help_text.style.to_rich_style();
        config.style_helptext_aliases = self
            .help_text
            .alias_style
            .as_ref()
            .map(StyleSpec::to_rich_style);
        config.padding_helptext = self.help_text.padding.to_rich_padding();
        config.style_padding_helptext = self.help_text.padding_style.to_rich_style();
        config.padding_helptext_deprecated = self.help_text.deprecated_padding.to_rich_padding();
        config.padding_helptext_first_line = self.help_text.first_line_padding.to_rich_padding();
        config.style_deprecated = self.help_text.deprecated_style.to_rich_style();

        config.style_errors_panel_border = self.errors.panel.border_style.to_rich_style();
        config.style_errors_panel_box = self.errors.panel.box_kind.map(BoxKind::to_rich_box);
        config.align_errors_panel = self.errors.panel.align.to_rich_align();
        config.padding_errors_panel = self.errors.panel.padding.to_rich_padding();
        config.style_errors_suggestion = self
            .errors
            .suggestion_style
            .as_ref()
            .map(StyleSpec::to_rich_style);
        config.style_errors_suggestion_command = self
            .errors
            .suggestion_command_style
            .as_ref()
            .map(StyleSpec::to_rich_style);
        config.style_padding_errors = self.errors.message_style.to_rich_style();
        config.style_aborted = self.errors.aborted_style.to_rich_style();
        config.padding_errors_suggestion = self.errors.suggestion_padding.to_rich_padding();
        config.padding_errors_epilogue = self.errors.epilogue_padding.to_rich_padding();
        config.errors_suggestion = self.errors.suggestion.clone();
        config.errors_epilogue = self.errors.epilogue.clone();
        config.errors_show_param_source = self.errors.show_parameter_source;
        config.errors_param_source_format =
            self.errors.parameter_source_template.as_str().to_owned();
        config.aborted_text = self.errors.aborted_text.clone();

        config.panel_title_string = self.strings.panel_title_template.as_str().to_owned();
        config.deprecated_string = self.strings.deprecated.clone();
        config.deprecated_with_reason_string =
            self.strings.deprecated_reason_template.as_str().to_owned();
        config.default_string = self.strings.default_template.as_str().to_owned();
        config.envvar_string = self.strings.environment_template.as_str().to_owned();
        config.required_short_string = self.strings.required_marker.clone();
        config.required_long_string = self.strings.required_text.clone();
        config.range_string = self.strings.range_template.as_str().to_owned();
        config.append_metavars_help_string =
            self.strings.appended_metavar_template.as_str().to_owned();
        config.append_range_help_string = self.strings.appended_range_template.as_str().to_owned();
        config.helptext_aliases_string = self.strings.aliases_template.as_str().to_owned();
        config.arguments_panel_title = self.strings.arguments_panel_title.clone();
        config.options_panel_title = self.strings.options_panel_title.clone();
        config.commands_panel_title = self.strings.commands_panel_title.clone();
        config.errors_panel_title = self.strings.errors_panel_title.clone();
        config.delimiter_comma = self.strings.list_delimiter.clone();
        config.delimiter_slash = self.strings.option_delimiter.clone();
    }
}

pub(crate) fn resolve_content(
    theme: ThemePreset,
    usage: &UsageLedger,
    text: &TextLedger,
    help_text: &HelpTextLedger,
    errors: &ErrorsLedger,
    strings: &StringsLedger,
) -> Result<ResolvedContentConfig, ConfigError> {
    let ledger = ContentRefs {
        usage,
        text,
        help_text,
        errors,
        strings,
    };
    preflight_content(&ledger)?;
    let defaults = content_defaults(theme);
    Ok(ResolvedContentConfig {
        usage: ResolvedUsageConfig {
            style: required("usage.style", &ledger.usage.style, defaults.usage.style)?,
            command_style: required(
                "usage.command_style",
                &ledger.usage.command_style,
                defaults.usage.command_style,
            )?,
            padding: required(
                "usage.padding",
                &ledger.usage.padding,
                defaults.usage.padding,
            )?,
            padding_style: required(
                "usage.padding_style",
                &ledger.usage.padding_style,
                defaults.usage.padding_style,
            )?,
        },
        text: ResolvedTextConfig {
            header: ResolvedHeaderTextConfig {
                content: optional(&ledger.text.header.content, defaults.text.header.content),
                style: required(
                    "text.header.style",
                    &ledger.text.header.style,
                    defaults.text.header.style,
                )?,
                padding: required(
                    "text.header.padding",
                    &ledger.text.header.padding,
                    defaults.text.header.padding,
                )?,
            },
            epilog: ResolvedEpilogTextConfig {
                style: required(
                    "text.epilog.style",
                    &ledger.text.epilog.style,
                    defaults.text.epilog.style,
                )?,
                padding: required(
                    "text.epilog.padding",
                    &ledger.text.epilog.padding,
                    defaults.text.epilog.padding,
                )?,
                padding_style: required(
                    "text.epilog.padding_style",
                    &ledger.text.epilog.padding_style,
                    defaults.text.epilog.padding_style,
                )?,
            },
            footer: ResolvedFooterTextConfig {
                content: optional(&ledger.text.footer.content, defaults.text.footer.content),
                style: required(
                    "text.footer.style",
                    &ledger.text.footer.style,
                    defaults.text.footer.style,
                )?,
                padding: required(
                    "text.footer.padding",
                    &ledger.text.footer.padding,
                    defaults.text.footer.padding,
                )?,
            },
            markup: required("text.markup", &ledger.text.markup, defaults.text.markup)?,
            emojis: optional(&ledger.text.emojis, defaults.text.emojis),
            paragraph_linebreaks: optional(
                &ledger.text.paragraph_linebreaks,
                defaults.text.paragraph_linebreaks,
            ),
        },
        help_text: ResolvedHelpTextConfig {
            first_line_style: required(
                "help_text.first_line_style",
                &ledger.help_text.first_line_style,
                defaults.help_text.first_line_style,
            )?,
            style: required(
                "help_text.style",
                &ledger.help_text.style,
                defaults.help_text.style,
            )?,
            alias_style: optional(
                &ledger.help_text.alias_style,
                defaults.help_text.alias_style,
            ),
            padding: required(
                "help_text.padding",
                &ledger.help_text.padding,
                defaults.help_text.padding,
            )?,
            padding_style: required(
                "help_text.padding_style",
                &ledger.help_text.padding_style,
                defaults.help_text.padding_style,
            )?,
            deprecated_padding: required(
                "help_text.deprecated_padding",
                &ledger.help_text.deprecated_padding,
                defaults.help_text.deprecated_padding,
            )?,
            first_line_padding: required(
                "help_text.first_line_padding",
                &ledger.help_text.first_line_padding,
                defaults.help_text.first_line_padding,
            )?,
            deprecated_style: required(
                "help_text.deprecated_style",
                &ledger.help_text.deprecated_style,
                defaults.help_text.deprecated_style,
            )?,
        },
        errors: ResolvedErrorsConfig {
            panel: ResolvedErrorPanelConfig {
                border_style: required(
                    "errors.panel.border_style",
                    &ledger.errors.panel.border_style,
                    defaults.errors.panel.border_style,
                )?,
                box_kind: optional(
                    &ledger.errors.panel.box_kind,
                    defaults.errors.panel.box_kind,
                ),
                align: required(
                    "errors.panel.align",
                    &ledger.errors.panel.align,
                    defaults.errors.panel.align,
                )?,
                padding: required(
                    "errors.panel.padding",
                    &ledger.errors.panel.padding,
                    defaults.errors.panel.padding,
                )?,
            },
            suggestion_style: optional(
                &ledger.errors.suggestion_style,
                defaults.errors.suggestion_style,
            ),
            suggestion_command_style: optional(
                &ledger.errors.suggestion_command_style,
                defaults.errors.suggestion_command_style,
            ),
            message_style: required(
                "errors.message_style",
                &ledger.errors.message_style,
                defaults.errors.message_style,
            )?,
            aborted_style: required(
                "errors.aborted_style",
                &ledger.errors.aborted_style,
                defaults.errors.aborted_style,
            )?,
            suggestion_padding: required(
                "errors.suggestion_padding",
                &ledger.errors.suggestion_padding,
                defaults.errors.suggestion_padding,
            )?,
            epilogue_padding: required(
                "errors.epilogue_padding",
                &ledger.errors.epilogue_padding,
                defaults.errors.epilogue_padding,
            )?,
            suggestion: optional(&ledger.errors.suggestion, defaults.errors.suggestion),
            epilogue: optional(&ledger.errors.epilogue, defaults.errors.epilogue),
            show_parameter_source: required(
                "errors.show_parameter_source",
                &ledger.errors.show_parameter_source,
                defaults.errors.show_parameter_source,
            )?,
            parameter_source_template: required(
                "errors.parameter_source_template",
                &ledger.errors.parameter_source_template,
                defaults.errors.parameter_source_template,
            )?,
            aborted_text: required(
                "errors.aborted_text",
                &ledger.errors.aborted_text,
                defaults.errors.aborted_text,
            )?,
        },
        strings: resolve_strings(ledger.strings, defaults.strings)?,
    })
}

fn resolve_strings(
    ledger: &StringsLedger,
    d: ResolvedStringsConfig,
) -> Result<ResolvedStringsConfig, ConfigError> {
    Ok(ResolvedStringsConfig {
        panel_title_template: required(
            "strings.panel_title_template",
            &ledger.panel_title_template,
            d.panel_title_template,
        )?,
        deprecated: required("strings.deprecated", &ledger.deprecated, d.deprecated)?,
        deprecated_reason_template: required(
            "strings.deprecated_reason_template",
            &ledger.deprecated_reason_template,
            d.deprecated_reason_template,
        )?,
        default_template: required(
            "strings.default_template",
            &ledger.default_template,
            d.default_template,
        )?,
        environment_template: required(
            "strings.environment_template",
            &ledger.environment_template,
            d.environment_template,
        )?,
        required_marker: required(
            "strings.required_marker",
            &ledger.required_marker,
            d.required_marker,
        )?,
        required_text: required(
            "strings.required_text",
            &ledger.required_text,
            d.required_text,
        )?,
        range_template: required(
            "strings.range_template",
            &ledger.range_template,
            d.range_template,
        )?,
        appended_metavar_template: required(
            "strings.appended_metavar_template",
            &ledger.appended_metavar_template,
            d.appended_metavar_template,
        )?,
        appended_range_template: required(
            "strings.appended_range_template",
            &ledger.appended_range_template,
            d.appended_range_template,
        )?,
        aliases_template: required(
            "strings.aliases_template",
            &ledger.aliases_template,
            d.aliases_template,
        )?,
        arguments_panel_title: required(
            "strings.arguments_panel_title",
            &ledger.arguments_panel_title,
            d.arguments_panel_title,
        )?,
        options_panel_title: required(
            "strings.options_panel_title",
            &ledger.options_panel_title,
            d.options_panel_title,
        )?,
        commands_panel_title: required(
            "strings.commands_panel_title",
            &ledger.commands_panel_title,
            d.commands_panel_title,
        )?,
        errors_panel_title: required(
            "strings.errors_panel_title",
            &ledger.errors_panel_title,
            d.errors_panel_title,
        )?,
        list_delimiter: required(
            "strings.list_delimiter",
            &ledger.list_delimiter,
            d.list_delimiter,
        )?,
        option_delimiter: required(
            "strings.option_delimiter",
            &ledger.option_delimiter,
            d.option_delimiter,
        )?,
    })
}

fn content_defaults(theme: ThemePreset) -> ResolvedContentConfig {
    let (usage_style, usage_command_style, deprecated_style, error_border) = match theme.color {
        ColorTheme::Default => ("yellow", "bold", "red", "red"),
        ColorTheme::Solarized => ("#b58900", "", "#6c71c4", "#dc322f"),
        ColorTheme::Nord => ("#ebcb8b", "", "#b48ead", "#bf616a"),
        ColorTheme::Magenta2 => ("magenta", "", "red", "red"),
    };
    let (header_padding, usage_padding, help_padding, epilog_padding, footer_padding) =
        match theme.format {
            FormatTheme::Box => (
                p([1, 1, 0, 1]),
                p([1, 1, 1, 1]),
                p([0, 1, 1, 1]),
                p([1, 1, 1, 1]),
                p([1, 1, 1, 1]),
            ),
            FormatTheme::Nu => (
                p([0, 1, 1, 1]),
                p([0, 1, 1, 1]),
                p([0, 1, 1, 1]),
                p([0, 0, 1, 1]),
                p([0, 0, 1, 1]),
            ),
            FormatTheme::Slim => (
                p([0, 0, 1, 0]),
                p([0, 0, 1, 0]),
                p([0, 0, 1, 0]),
                p([0, 0, 1, 0]),
                p([0, 0, 1, 0]),
            ),
            FormatTheme::Modern => (
                p([1, 2, 0, 3]),
                p([1, 2, 1, 2]),
                p([0, 2, 1, 2]),
                p([0, 2, 1, 2]),
                p([0, 2, 1, 2]),
            ),
        };
    let mut strings = ResolvedStringsConfig {
        panel_title_template: t("{}"),
        deprecated: "[deprecated]".to_owned(),
        deprecated_reason_template: t("[deprecated: {}]"),
        default_template: t("[default: {}]"),
        environment_template: t("[env var: {}]"),
        required_marker: "*".to_owned(),
        required_text: "[required]".to_owned(),
        range_template: t("[{}]"),
        appended_metavar_template: t("({})"),
        appended_range_template: t("[range: {}]"),
        aliases_template: t("Aliases: {}"),
        arguments_panel_title: "Arguments".to_owned(),
        options_panel_title: "Options".to_owned(),
        commands_panel_title: "Commands".to_owned(),
        errors_panel_title: "Error".to_owned(),
        list_delimiter: ",".to_owned(),
        option_delimiter: "/".to_owned(),
    };
    match theme.format {
        FormatTheme::Box => {}
        FormatTheme::Nu => {
            strings.deprecated = "(Deprecated)".to_owned();
            strings.deprecated_reason_template = t("(Deprecated: {})");
            strings.default_template = t("(Default: {})");
            strings.environment_template = t("(Env: {})");
            strings.required_marker = "#".to_owned();
            strings.required_text = "(Required)".to_owned();
            strings.range_template = t("{}");
            strings.appended_metavar_template = t("[{}]");
            strings.appended_range_template = t("(Range: {})");
        }
        FormatTheme::Slim => {
            strings.panel_title_template = t("{}:");
            strings.default_template = t("[default={}]");
        }
        FormatTheme::Modern => {
            strings.default_template = t("[default={}]");
            strings.environment_template = t("[env={}]");
            strings.appended_metavar_template = t("[{}]");
            strings.appended_range_template = t("[{}]");
            strings.list_delimiter = ", ".to_owned();
            strings.option_delimiter = " / ".to_owned();
        }
    }
    ResolvedContentConfig {
        usage: ResolvedUsageConfig {
            style: s(usage_style),
            command_style: s(usage_command_style),
            padding: usage_padding,
            padding_style: s(""),
        },
        text: ResolvedTextConfig {
            header: ResolvedHeaderTextConfig {
                content: None,
                style: s(""),
                padding: header_padding,
            },
            epilog: ResolvedEpilogTextConfig {
                style: s(""),
                padding: epilog_padding,
                padding_style: s(""),
            },
            footer: ResolvedFooterTextConfig {
                content: None,
                style: s(""),
                padding: footer_padding,
            },
            markup: TextMarkup::Ansi,
            emojis: None,
            paragraph_linebreaks: None,
        },
        help_text: ResolvedHelpTextConfig {
            first_line_style: s(""),
            style: s("dim"),
            alias_style: None,
            padding: help_padding,
            padding_style: s(""),
            deprecated_padding: p([0; 4]),
            first_line_padding: p([0; 4]),
            deprecated_style: s(deprecated_style),
        },
        errors: ResolvedErrorsConfig {
            panel: ResolvedErrorPanelConfig {
                border_style: s(error_border),
                box_kind: Some(BoxKind::Rounded),
                align: Align::Left,
                padding: p([0, 0, 1, 0]),
            },
            suggestion_style: None,
            suggestion_command_style: None,
            message_style: s(""),
            aborted_style: s("red"),
            suggestion_padding: p([0, 1, 0, 1]),
            epilogue_padding: p([0, 1, 1, 1]),
            suggestion: None,
            epilogue: None,
            show_parameter_source: false,
            parameter_source_template: t(" (from {})"),
            aborted_text: "Aborted.".to_owned(),
        },
        strings,
    }
}

fn s(value: &str) -> StyleSpec {
    StyleSpec::canonical(value)
}
fn p(values: [u32; 4]) -> Padding {
    Padding::canonical(values)
}
fn t(value: &str) -> TemplateSpec {
    TemplateSpec::parse(value).expect("canonical template is valid")
}

fn required<T: Clone>(
    path: &'static str,
    cell: &Ledger<T>,
    inherited: T,
) -> Result<T, ConfigError> {
    match cell {
        Ledger::Inherit => Ok(inherited),
        Ledger::Null => Err(error(
            ConfigErrorCode::NullNotAllowed,
            path,
            "null is not allowed",
        )),
        Ledger::Value(value) => Ok(value.clone()),
    }
}

fn optional<T: Clone>(cell: &Ledger<T>, inherited: Option<T>) -> Option<T> {
    match cell {
        Ledger::Inherit => inherited,
        Ledger::Null => None,
        Ledger::Value(value) => Some(value.clone()),
    }
}

fn error(code: ConfigErrorCode, path: &'static str, detail: &'static str) -> ConfigError {
    ConfigError {
        code,
        path: path.to_owned(),
        detail: detail.to_owned(),
    }
}

fn required_cell<T>(path: &'static str, cell: &Ledger<T>) -> Result<(), ConfigError> {
    if matches!(cell, Ledger::Null) {
        return Err(error(
            ConfigErrorCode::NullNotAllowed,
            path,
            "null is not allowed",
        ));
    }
    Ok(())
}

fn text_cell(path: &'static str, cell: &Ledger<String>, nullable: bool) -> Result<(), ConfigError> {
    if !nullable {
        required_cell(path, cell)?;
    }
    if let Ledger::Value(value) = cell {
        if value.len() > MAX_TEXT_BYTES {
            return Err(error(
                ConfigErrorCode::LimitExceeded,
                path,
                "text exceeds 65535 UTF-8 bytes",
            ));
        }
    }
    Ok(())
}

struct ContentRefs<'a> {
    usage: &'a UsageLedger,
    text: &'a TextLedger,
    help_text: &'a HelpTextLedger,
    errors: &'a ErrorsLedger,
    strings: &'a StringsLedger,
}

fn preflight_content(ledger: &ContentRefs<'_>) -> Result<(), ConfigError> {
    required_cell("usage.style", &ledger.usage.style)?;
    required_cell("usage.command_style", &ledger.usage.command_style)?;
    required_cell("usage.padding", &ledger.usage.padding)?;
    required_cell("usage.padding_style", &ledger.usage.padding_style)?;
    text_cell("text.header.content", &ledger.text.header.content, true)?;
    required_cell("text.header.style", &ledger.text.header.style)?;
    required_cell("text.header.padding", &ledger.text.header.padding)?;
    required_cell(
        "help_text.first_line_style",
        &ledger.help_text.first_line_style,
    )?;
    required_cell("help_text.style", &ledger.help_text.style)?;
    required_cell("help_text.padding", &ledger.help_text.padding)?;
    required_cell("help_text.padding_style", &ledger.help_text.padding_style)?;
    required_cell(
        "help_text.deprecated_padding",
        &ledger.help_text.deprecated_padding,
    )?;
    required_cell(
        "help_text.first_line_padding",
        &ledger.help_text.first_line_padding,
    )?;
    required_cell(
        "help_text.deprecated_style",
        &ledger.help_text.deprecated_style,
    )?;
    required_cell("text.epilog.style", &ledger.text.epilog.style)?;
    required_cell("text.epilog.padding", &ledger.text.epilog.padding)?;
    required_cell(
        "text.epilog.padding_style",
        &ledger.text.epilog.padding_style,
    )?;
    text_cell("text.footer.content", &ledger.text.footer.content, true)?;
    required_cell("text.footer.style", &ledger.text.footer.style)?;
    required_cell("text.footer.padding", &ledger.text.footer.padding)?;
    required_cell("text.markup", &ledger.text.markup)?;
    text_cell(
        "text.paragraph_linebreaks",
        &ledger.text.paragraph_linebreaks,
        true,
    )?;
    required_cell(
        "errors.panel.border_style",
        &ledger.errors.panel.border_style,
    )?;
    required_cell("errors.panel.align", &ledger.errors.panel.align)?;
    required_cell("errors.panel.padding", &ledger.errors.panel.padding)?;
    required_cell("errors.message_style", &ledger.errors.message_style)?;
    required_cell("errors.aborted_style", &ledger.errors.aborted_style)?;
    required_cell(
        "errors.suggestion_padding",
        &ledger.errors.suggestion_padding,
    )?;
    required_cell("errors.epilogue_padding", &ledger.errors.epilogue_padding)?;
    text_cell("errors.suggestion", &ledger.errors.suggestion, true)?;
    text_cell("errors.epilogue", &ledger.errors.epilogue, true)?;
    required_cell(
        "errors.show_parameter_source",
        &ledger.errors.show_parameter_source,
    )?;
    required_cell(
        "errors.parameter_source_template",
        &ledger.errors.parameter_source_template,
    )?;
    text_cell("errors.aborted_text", &ledger.errors.aborted_text, false)?;
    validate_strings(ledger.strings)
}

fn validate_strings(ledger: &StringsLedger) -> Result<(), ConfigError> {
    required_cell("strings.panel_title_template", &ledger.panel_title_template)?;
    text_cell("strings.deprecated", &ledger.deprecated, false)?;
    required_cell(
        "strings.deprecated_reason_template",
        &ledger.deprecated_reason_template,
    )?;
    required_cell("strings.default_template", &ledger.default_template)?;
    required_cell("strings.environment_template", &ledger.environment_template)?;
    text_cell("strings.required_marker", &ledger.required_marker, false)?;
    text_cell("strings.required_text", &ledger.required_text, false)?;
    required_cell("strings.range_template", &ledger.range_template)?;
    required_cell(
        "strings.appended_metavar_template",
        &ledger.appended_metavar_template,
    )?;
    required_cell(
        "strings.appended_range_template",
        &ledger.appended_range_template,
    )?;
    required_cell("strings.aliases_template", &ledger.aliases_template)?;
    text_cell(
        "strings.arguments_panel_title",
        &ledger.arguments_panel_title,
        false,
    )?;
    text_cell(
        "strings.options_panel_title",
        &ledger.options_panel_title,
        false,
    )?;
    text_cell(
        "strings.commands_panel_title",
        &ledger.commands_panel_title,
        false,
    )?;
    text_cell(
        "strings.errors_panel_title",
        &ledger.errors_panel_title,
        false,
    )?;
    text_cell("strings.list_delimiter", &ledger.list_delimiter, false)?;
    text_cell("strings.option_delimiter", &ledger.option_delimiter, false)
}

struct ContentMut<'a> {
    usage: &'a mut UsageLedger,
    text: &'a mut TextLedger,
    help_text: &'a mut HelpTextLedger,
    errors: &'a mut ErrorsLedger,
    strings: &'a mut StringsLedger,
}

struct ContentPatches {
    usage: UsagePatch,
    text: TextPatch,
    help_text: HelpTextPatch,
    errors: ErrorsPatch,
    strings: StringsPatch,
}

// The flat generated root owns five corresponding ledgers and patches; keeping
// them explicit prevents a second public umbrella schema.
#[allow(clippy::too_many_arguments)]
pub(crate) fn apply_content_patch(
    usage: &mut UsageLedger,
    text: &mut TextLedger,
    help_text: &mut HelpTextLedger,
    errors: &mut ErrorsLedger,
    strings: &mut StringsLedger,
    usage_patch: UsagePatch,
    text_patch: TextPatch,
    help_text_patch: HelpTextPatch,
    errors_patch: ErrorsPatch,
    strings_patch: StringsPatch,
) {
    let ledger = ContentMut {
        usage,
        text,
        help_text,
        errors,
        strings,
    };
    let patch = ContentPatches {
        usage: usage_patch,
        text: text_patch,
        help_text: help_text_patch,
        errors: errors_patch,
        strings: strings_patch,
    };
    apply(&mut ledger.usage.style, patch.usage.style);
    apply(&mut ledger.usage.command_style, patch.usage.command_style);
    apply(&mut ledger.usage.padding, patch.usage.padding);
    apply(&mut ledger.usage.padding_style, patch.usage.padding_style);

    apply(&mut ledger.text.header.content, patch.text.header.content);
    apply(&mut ledger.text.header.style, patch.text.header.style);
    apply(&mut ledger.text.header.padding, patch.text.header.padding);
    apply(&mut ledger.text.epilog.style, patch.text.epilog.style);
    apply(&mut ledger.text.epilog.padding, patch.text.epilog.padding);
    apply(
        &mut ledger.text.epilog.padding_style,
        patch.text.epilog.padding_style,
    );
    apply(&mut ledger.text.footer.content, patch.text.footer.content);
    apply(&mut ledger.text.footer.style, patch.text.footer.style);
    apply(&mut ledger.text.footer.padding, patch.text.footer.padding);
    apply(&mut ledger.text.markup, patch.text.markup);
    apply(&mut ledger.text.emojis, patch.text.emojis);
    apply(
        &mut ledger.text.paragraph_linebreaks,
        patch.text.paragraph_linebreaks,
    );

    apply(
        &mut ledger.help_text.first_line_style,
        patch.help_text.first_line_style,
    );
    apply(&mut ledger.help_text.style, patch.help_text.style);
    apply(
        &mut ledger.help_text.alias_style,
        patch.help_text.alias_style,
    );
    apply(&mut ledger.help_text.padding, patch.help_text.padding);
    apply(
        &mut ledger.help_text.padding_style,
        patch.help_text.padding_style,
    );
    apply(
        &mut ledger.help_text.deprecated_padding,
        patch.help_text.deprecated_padding,
    );
    apply(
        &mut ledger.help_text.first_line_padding,
        patch.help_text.first_line_padding,
    );
    apply(
        &mut ledger.help_text.deprecated_style,
        patch.help_text.deprecated_style,
    );

    apply(
        &mut ledger.errors.panel.border_style,
        patch.errors.panel.border_style,
    );
    apply(
        &mut ledger.errors.panel.box_kind,
        patch.errors.panel.box_kind,
    );
    apply(&mut ledger.errors.panel.align, patch.errors.panel.align);
    apply(&mut ledger.errors.panel.padding, patch.errors.panel.padding);
    apply(
        &mut ledger.errors.suggestion_style,
        patch.errors.suggestion_style,
    );
    apply(
        &mut ledger.errors.suggestion_command_style,
        patch.errors.suggestion_command_style,
    );
    apply(&mut ledger.errors.message_style, patch.errors.message_style);
    apply(&mut ledger.errors.aborted_style, patch.errors.aborted_style);
    apply(
        &mut ledger.errors.suggestion_padding,
        patch.errors.suggestion_padding,
    );
    apply(
        &mut ledger.errors.epilogue_padding,
        patch.errors.epilogue_padding,
    );
    apply(&mut ledger.errors.suggestion, patch.errors.suggestion);
    apply(&mut ledger.errors.epilogue, patch.errors.epilogue);
    apply(
        &mut ledger.errors.show_parameter_source,
        patch.errors.show_parameter_source,
    );
    apply(
        &mut ledger.errors.parameter_source_template,
        patch.errors.parameter_source_template,
    );
    apply(&mut ledger.errors.aborted_text, patch.errors.aborted_text);

    apply(
        &mut ledger.strings.panel_title_template,
        patch.strings.panel_title_template,
    );
    apply(&mut ledger.strings.deprecated, patch.strings.deprecated);
    apply(
        &mut ledger.strings.deprecated_reason_template,
        patch.strings.deprecated_reason_template,
    );
    apply(
        &mut ledger.strings.default_template,
        patch.strings.default_template,
    );
    apply(
        &mut ledger.strings.environment_template,
        patch.strings.environment_template,
    );
    apply(
        &mut ledger.strings.required_marker,
        patch.strings.required_marker,
    );
    apply(
        &mut ledger.strings.required_text,
        patch.strings.required_text,
    );
    apply(
        &mut ledger.strings.range_template,
        patch.strings.range_template,
    );
    apply(
        &mut ledger.strings.appended_metavar_template,
        patch.strings.appended_metavar_template,
    );
    apply(
        &mut ledger.strings.appended_range_template,
        patch.strings.appended_range_template,
    );
    apply(
        &mut ledger.strings.aliases_template,
        patch.strings.aliases_template,
    );
    apply(
        &mut ledger.strings.arguments_panel_title,
        patch.strings.arguments_panel_title,
    );
    apply(
        &mut ledger.strings.options_panel_title,
        patch.strings.options_panel_title,
    );
    apply(
        &mut ledger.strings.commands_panel_title,
        patch.strings.commands_panel_title,
    );
    apply(
        &mut ledger.strings.errors_panel_title,
        patch.strings.errors_panel_title,
    );
    apply(
        &mut ledger.strings.list_delimiter,
        patch.strings.list_delimiter,
    );
    apply(
        &mut ledger.strings.option_delimiter,
        patch.strings.option_delimiter,
    );
}

fn apply<T>(cell: &mut Ledger<T>, patch: Patch<T>) {
    match patch {
        Patch::Absent => {}
        Patch::Inherit => *cell = Ledger::Inherit,
        Patch::Null => *cell = Ledger::Null,
        Patch::Value(value) => *cell = Ledger::Value(value),
    }
}
