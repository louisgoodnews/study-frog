//! Plans a rename of a folder or file within its parent folder, with the link rewrites it needs.

use studyfrog_store::stackmap::parent_folder;

use crate::folder_ops_path::{check_not_root_or_essential, sanitize_new_name, sanitize_rel_path};
use crate::folder_ops_types::RenamePlan;
use crate::folder_ops_walk::{collect_link_rewrites, walk_rel_files};
use crate::session::{ServiceError, VaultSession};

/// Plan renaming a folder or file within its parent directory.
pub fn plan_rename(
    session: &VaultSession,
    src: &str,
    new_name: &str,
) -> Result<RenamePlan, ServiceError> {
    let clean_src = sanitize_rel_path(src)?;
    check_not_root_or_essential(&clean_src)?;
    let clean_name = sanitize_new_name(new_name)?;
    let src_path = session.root.join(&clean_src);
    if !src_path.exists() {
        return Err(ServiceError::Invalid(format!(
            "\"{clean_src}\" does not exist"
        )));
    }
    let parent = parent_folder(&clean_src);
    let dst = if parent.is_empty() {
        clean_name
    } else {
        format!("{parent}/{clean_name}")
    };
    if dst == clean_src {
        return Err(ServiceError::Invalid(
            "source and destination names are the same".into(),
        ));
    }
    if session.root.join(&dst).exists() {
        return Err(ServiceError::Invalid(format!("\"{dst}\" already exists")));
    }
    let is_folder = src_path.is_dir();
    let mut files = Vec::new();
    if is_folder {
        let inside = walk_rel_files(&session.root, &clean_src)?;
        for file in inside {
            let sub = file[clean_src.len() + 1..].to_owned();
            files.push((file, format!("{dst}/{sub}")));
        }
    } else {
        files.push((clean_src.clone(), dst.clone()));
    }
    let link_rewrites = collect_link_rewrites(session, &files)?;
    Ok(RenamePlan {
        src: clean_src,
        dst,
        is_folder,
        files,
        link_rewrites,
    })
}
