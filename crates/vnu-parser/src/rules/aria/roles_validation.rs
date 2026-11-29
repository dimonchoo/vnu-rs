use super::roles::VALID_ARIA_ROLES;
use crate::context::ElementContext;
use vnu_core::VNuMessage;

pub fn validate_roles(tag: &ElementContext, elem_name: &str, msgs: &mut Vec<VNuMessage>) {
    if let Some(role_attr) = tag.get_attr("role") {
        let is_pres = role_attr.eq_ignore_ascii_case("presentation");
        let is_none = role_attr.eq_ignore_ascii_case("none");
        if is_pres || is_none {
            let role_name = if is_pres { "presentation" } else { "none" };
            let has_tabindex = tag.has_attr("tabindex");
            let has_global_aria = tag
                .attrs
                .iter()
                .any(|(k, _)| k.starts_with("aria-") && !matches!(k.as_str(), "aria-hidden"));

            if has_tabindex && has_global_aria {
                msgs.push(VNuMessage::warning(
                    format!(
                        "The “{}” role does not affect elements that have a “tabindex” attribute and global ARIA attributes.",
                        role_name
                    ),
                    tag.line,
                    tag.col,
                ));
            } else if has_tabindex {
                msgs.push(VNuMessage::warning(
                    format!(
                        "The “{}” role does not affect elements that have a “tabindex” attribute.",
                        role_name
                    ),
                    tag.line,
                    tag.col,
                ));
            } else if has_global_aria {
                msgs.push(VNuMessage::warning(
                    format!(
                        "The “{}” role does not affect elements that have global ARIA attributes.",
                        role_name
                    ),
                    tag.line,
                    tag.col,
                ));
            }
        }
        // The schema sees the first valid role only
        // (RoleAttributeFilteringContentHandlerWrapper), so the value is bad only
        // when no token is a role.
        let has_invalid = !role_attr.trim().is_empty()
            && !role_attr.split_whitespace().any(|token| {
                VALID_ARIA_ROLES
                    .iter()
                    .any(|&r| r.eq_ignore_ascii_case(token))
            });
        if has_invalid {
            msgs.push(VNuMessage::error(
                format!(
                    "Bad value “{}” for attribute “role” on element “{}”.",
                    role_attr, elem_name
                ),
                tag.line,
                tag.col,
            ));
        }
    }
}
