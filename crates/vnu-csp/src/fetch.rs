//! `org.htmlunit.csp.FetchDirectiveKind`.

/// The fetch directives, which take a source-expression list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FetchDirectiveKind {
    ChildSrc,
    ConnectSrc,
    DefaultSrc,
    FontSrc,
    FrameSrc,
    ImgSrc,
    ManifestSrc,
    MediaSrc,
    ObjectSrc,
    PrefetchSrc,
    ScriptSrcAttr,
    ScriptSrc,
    ScriptSrcElem,
    StyleSrcAttr,
    StyleSrc,
    StyleSrcElem,
    WorkerSrc,
}

impl FetchDirectiveKind {
    /// `FetchDirectiveKind.fromString`, for a lowercase directive name.
    pub fn from_name(name: &str) -> Option<FetchDirectiveKind> {
        use FetchDirectiveKind::*;
        Some(match name {
            "child-src" => ChildSrc,
            "connect-src" => ConnectSrc,
            "default-src" => DefaultSrc,
            "font-src" => FontSrc,
            "frame-src" => FrameSrc,
            "img-src" => ImgSrc,
            "manifest-src" => ManifestSrc,
            "media-src" => MediaSrc,
            "object-src" => ObjectSrc,
            "prefetch-src" => PrefetchSrc,
            "script-src-attr" => ScriptSrcAttr,
            "script-src" => ScriptSrc,
            "script-src-elem" => ScriptSrcElem,
            "style-src-attr" => StyleSrcAttr,
            "style-src" => StyleSrc,
            "style-src-elem" => StyleSrcElem,
            "worker-src" => WorkerSrc,
            _ => return None,
        })
    }

    /// `FetchDirectiveKind.getFetchDirectiveFallbackList`. `default-src` and
    /// `child-src` have none; Java throws for them, and no query asks.
    pub(crate) fn fallback_list(self) -> &'static [FetchDirectiveKind] {
        use FetchDirectiveKind::*;
        match self {
            ScriptSrc => &[ScriptSrc, DefaultSrc],
            ScriptSrcElem => &[ScriptSrcElem, ScriptSrc, DefaultSrc],
            ScriptSrcAttr => &[ScriptSrcAttr, ScriptSrc, DefaultSrc],
            StyleSrc => &[StyleSrc, DefaultSrc],
            StyleSrcElem => &[StyleSrcElem, StyleSrc, DefaultSrc],
            StyleSrcAttr => &[StyleSrcAttr, StyleSrc, DefaultSrc],
            WorkerSrc => &[WorkerSrc, ChildSrc, ScriptSrc, DefaultSrc],
            ConnectSrc => &[ConnectSrc, DefaultSrc],
            ManifestSrc => &[ManifestSrc, DefaultSrc],
            PrefetchSrc => &[PrefetchSrc, DefaultSrc],
            ObjectSrc => &[ObjectSrc, DefaultSrc],
            FrameSrc => &[FrameSrc, ChildSrc, DefaultSrc],
            MediaSrc => &[MediaSrc, DefaultSrc],
            FontSrc => &[FontSrc, DefaultSrc],
            ImgSrc => &[ImgSrc, DefaultSrc],
            DefaultSrc | ChildSrc => &[],
        }
    }
}
