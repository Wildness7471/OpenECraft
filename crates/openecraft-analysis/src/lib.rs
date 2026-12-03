//! The analysis of a project with the built-in checks and reports, and the exports
//! and checks of core that need it. Core takes the analysis and the reports from its
//! callers; this crate is where the built-in ones are put together. The built-in
//! registries themselves are still in `openecraft-core`.

use openecraft_core::analysis::Analysis;
use openecraft_core::archive::ArchiveOptions;
use openecraft_core::model::Project;
use openecraft_core::verify::Verification;

/// The analysis with the built-in reports.
pub fn builtin_analysis(prj: &Project) -> Analysis {
    Analysis::with_builtin(prj)
}

/// The analysis with the built-in reports and the issues of the built-in checks.
pub fn checked_analysis(prj: &Project) -> Analysis {
    Analysis::checked(prj)
}

/// The built-in reports.
pub fn builtin_reports() -> Vec<openecraft_core::ext::Report> {
    openecraft_core::reports::builtin()
}

/// One page as SVG, drawn with the built-in analysis.
pub fn page_svg(prj: &Project, page_i: usize) -> String {
    openecraft_core::svg::page_svg_with(prj, &builtin_analysis(prj), page_i)
}

/// Pages as one DXF drawing, drawn with the built-in analysis.
pub fn pages_dxf(prj: &Project, pages: &[usize]) -> String {
    openecraft_core::dxf::pages_dxf_with(prj, &builtin_analysis(prj), pages)
}

/// The archive of a project with the PDF drawn with the built-in reports.
pub fn archive(prj: &Project, opts: &ArchiveOptions) -> Vec<u8> {
    openecraft_core::archive::archive_with(prj, opts, builtin_reports())
}

/// Checks a project against the analysis with the built-in checks.
pub fn verify(prj: &Project) -> Verification {
    openecraft_core::verify::verify_with(prj, &checked_analysis(prj))
}
