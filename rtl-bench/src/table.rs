//! The Designs table of README.md, between marker comments.

use crate::design::Loaded;
use crate::schema::Category;

pub const BEGIN: &str = "<!-- designs:begin -->";
pub const END: &str = "<!-- designs:end -->";

fn cell(s: &str) -> String {
    s.replace('|', "\\|")
}

/// `owner/name` of a repository address.
fn short(repository: &str) -> String {
    let mut parts = repository.trim_end_matches('/').rsplit('/');
    let name = parts.next().unwrap_or("");
    format!("{}/{name}", parts.next().unwrap_or(""))
}

/// One table per category, then the pinned commits and licences in a folded table.
pub fn render(designs: &[Loaded]) -> String {
    let variants: usize = designs.iter().map(|d| d.file.variant.len()).sum();
    let mut t = format!(
        "**{} designs, {variants} variants.** ▶ marks a variant with a testbench and workloads.\n",
        designs.len()
    );
    for c in Category::ALL {
        let group = designs.iter().filter(|d| d.file.design.category == c);
        let mut rows = String::new();
        for d in group {
            let mut languages: Vec<_> = Vec::new();
            let mut ids = Vec::new();
            for v in &d.file.variant {
                let l = v.synth.language.title();
                if !languages.contains(&l) {
                    languages.push(l);
                }
                let run = if v.sim.is_some() { " ▶" } else { "" };
                ids.push(format!("`{}`{run}", v.id));
            }
            rows += &format!(
                "| [**{}**]({}) | {} | {} | {} |\n",
                cell(&d.file.design.name),
                d.file.source.repository,
                cell(&d.file.design.description),
                cell(&ids.join("<br>")),
                languages.join(", ")
            );
        }
        if !rows.is_empty() {
            t += &format!(
                "\n### {}\n\n| Design | What it is | Variants | Language |\n|---|---|---|---|\n{rows}",
                c.title()
            );
        }
    }
    t += "\n<details>\n<summary><b>Pinned commits and licences</b></summary>\n\n";
    t += "| Design | Upstream | Licence | Source |\n|---|---|---|---|\n";
    for d in designs {
        let s = &d.file.source;
        t += &format!(
            "| `{}` | [{}]({}) at `{}` | {} | {} |\n",
            d.file.design.id,
            cell(&short(&s.repository)),
            s.repository,
            &s.commit[..s.commit.len().min(12)],
            cell(&s.licence),
            s.mode.as_str()
        );
    }
    t += "\n</details>\n";
    t
}

/// Replace what is between the markers.
pub fn splice(readme: &str, table: &str) -> Result<String, String> {
    let b = readme
        .find(BEGIN)
        .ok_or_else(|| format!("README.md: marker `{BEGIN}` is missing"))?;
    let e = readme
        .find(END)
        .ok_or_else(|| format!("README.md: marker `{END}` is missing"))?;
    if e < b {
        return Err(format!("README.md: `{END}` comes before `{BEGIN}`"));
    }
    Ok(format!("{}{BEGIN}\n{table}{}", &readme[..b], &readme[e..]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_repository_is_shown_as_owner_and_name() {
        assert_eq!(short("https://github.com/lowRISC/ibex/"), "lowRISC/ibex");
    }

    #[test]
    fn splice_replaces_only_the_table() {
        let readme = format!("intro\n{BEGIN}\nold\n{END}\noutro\n");
        let out = splice(&readme, "new\n").unwrap();
        assert_eq!(out, format!("intro\n{BEGIN}\nnew\n{END}\noutro\n"));
        assert_eq!(splice(&out, "new\n").unwrap(), out);
    }

    #[test]
    fn splice_needs_both_markers() {
        let err = splice("text", "x").unwrap_err();
        assert!(err.contains(BEGIN), "{err}");
        let err = splice(&format!("{BEGIN}\n"), "x").unwrap_err();
        assert!(err.contains(END), "{err}");
        let err = splice(&format!("{END}\n{BEGIN}\n"), "x").unwrap_err();
        assert!(err.contains("comes before"), "{err}");
    }
}
