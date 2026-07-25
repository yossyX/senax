use anyhow::Result;
use askama::Template;
use compact_str::CompactString;
use indexmap::IndexMap;
use regex::Regex;
use std::{
    collections::{BTreeSet, HashMap, HashSet},
    ffi::OsString,
    fs,
    path::Path,
    sync::Arc,
};

use crate::model_generator::analyzer::UnifiedGroup;
use crate::schema::is_mysql_mode;
use crate::schema::{ConfigDef, GroupsDef, ModelDef, StringOrArray, Timestampable, to_id_name};
use crate::{SEPARATED_BASE_FILES, filters};
use crate::{common::ToCase, schema::Joinable};
use crate::{
    common::{OVERWRITTEN_MSG, fs_write},
    model_generator::analyzer,
};

mod impl_domain;

#[allow(clippy::too_many_arguments)]
pub fn write_base_group_files(
    db_repositories_dir: &Path,
    db: &str,
    config: &ConfigDef,
    unified_name: &str,
    groups: &GroupsDef,
    unified_group: &UnifiedGroup,
    unified_groups: &[UnifiedGroup],
    filter_unified_map: HashMap<(String, String), String>,
    filter_unified_names: BTreeSet<String>,
    ref_db: &BTreeSet<(String, String)>,
    remove_files: &mut HashSet<OsString>,
) -> Result<()> {
    let base_dir = db_repositories_dir.join(unified_name);
    let file_path = base_dir.join("Cargo.toml");
    remove_files.remove(file_path.as_os_str());

    #[derive(Template)]
    #[template(path = "db/base_repositories/_Cargo.toml", escape = "none")]
    struct Template<'a> {
        db: &'a str,
        unified_name: &'a str,
    }

    let mut content = Template { db, unified_name }.render()?;
    let mut db_chk = HashSet::new();
    for (db, group) in ref_db {
        let db = &db.to_snake();
        if !db_chk.contains(db) {
            db_chk.insert(db.to_string());
            content = content.replace(
                "[dependencies]",
                &format!(
                    "[dependencies]\ndb_{} = {{ package = \"_db_{}\", path = \"../../../_{}/base\" }}",
                    db, db, db
                ),
            );
        }
        let group = &group.to_snake();
        content = content.replace(
            "[dependencies]",
            &format!(
                "[dependencies]\n_repo_{}_{} = {{ path = \"../../../_{}/repositories/{}\" }}",
                db, group, db, group
            ),
        );
    }
    for (g, m) in &unified_group.ref_unified_groups {
        let db = &db.to_snake();
        let unified = format!("{}__{}", g.to_snake(), m.to_snake());
        content = content.replace(
            "[dependencies]",
            &format!(
                "[dependencies]\n_base_repo_{}_{} = {{ path = \"../{}\" }}",
                db, unified, unified
            ),
        );
    }
    for unified in &filter_unified_names {
        let db = &db.to_snake();
        content = content.replace(
            "[dependencies]",
            &format!(
                "[dependencies]\n_base_filter_{}_{} = {{ path = \"../../base_filters/{}\" }}",
                db, unified, unified
            ),
        );
    }

    fs_write(file_path, &*content)?;

    let src_dir = base_dir.join("src");
    let file_path = src_dir.join("lib.rs");
    remove_files.remove(file_path.as_os_str());

    #[derive(Template)]
    #[template(path = "db/base_repositories/src/lib.rs", escape = "none")]
    struct LibTemplate<'a> {
        pub config: &'a ConfigDef,
        pub groups: &'a GroupsDef,
    }

    let tpl = LibTemplate { config, groups };
    fs_write(file_path, tpl.render()?)?;

    #[derive(Template)]
    #[template(path = "db/base_repositories/src/repositories.rs", escape = "none")]
    struct RepositoriesTemplate<'a> {
        pub groups: &'a GroupsDef,
    }

    let file_path = src_dir.join("repositories.rs");
    remove_files.remove(file_path.as_os_str());
    let tpl = RepositoriesTemplate { groups };
    fs_write(file_path, tpl.render()?)?;

    let model_models_dir = src_dir.join("repositories");
    for (group_name, defs) in groups {
        let mod_names: BTreeSet<String> = defs
            .iter()
            .filter(|(_, d)| !d.abstract_mode)
            .map(|(_, d)| d.mod_name())
            .collect();
        let unified_names: BTreeSet<(String, String)> = unified_group
            .nodes
            .iter()
            .filter(|((g, _), mark)| g.as_str().eq(group_name) && *mark == &analyzer::Mark::Ref)
            .map(|((_, model_name), _)| {
                let u = UnifiedGroup::unified_name_from_rel(
                    unified_groups,
                    &[group_name.to_string(), model_name.to_string()],
                );
                (u, model_name.as_str().to_snake())
            })
            .collect();

        let mut base_output = String::new();
        let model_group_dir = model_models_dir.join(group_name.to_snake());
        let model_group_base_dir = model_group_dir.join("_base");
        for (model_name, def) in defs {
            let table_name = def.table_name();
            let mod_name = def.mod_name();
            let mod_name = &mod_name;
            if !def.abstract_mode {
                let mut force_indexes = Vec::new();
                if is_mysql_mode() {
                    let (_, _, idx_map) = crate::migration_generator::make_table_def(def, config)?;
                    for (index_name, index_def) in &def.merged_indexes {
                        for (force_index_name, force_index_def) in &index_def.force_index_on {
                            let force_index_def = force_index_def.clone().unwrap_or_default();
                            let includes = force_index_def
                                .includes
                                .unwrap_or(StringOrArray::One(force_index_name.clone()));
                            let mut cond: Vec<_> = includes
                                .to_vec()
                                .iter()
                                .map(|v| format!("filter_digest.contains({:?})", v))
                                .collect();
                            let excludes = force_index_def
                                .excludes
                                .unwrap_or(StringOrArray::Many(vec![]));
                            for v in excludes.to_vec() {
                                cond.push(format!("!filter_digest.contains({:?})", v));
                            }
                            let idx = idx_map.get(index_name).unwrap();
                            let idx: String = format!("{:?}", filters::_to_db_col(idx, true));
                            force_indexes.push((cond.join(" && "), idx));
                        }
                    }
                }

                #[derive(Template)]
                #[template(
                    path = "db/base_repositories/src/group/base/_table.rs",
                    escape = "none"
                )]
                struct GroupBaseTableTemplate<'a> {
                    pub db: &'a str,
                    pub group_name: &'a str,
                    pub mod_name: &'a str,
                    pub model_name: &'a str,
                    pub pascal_name: &'a str,
                    pub table_name: &'a str,
                    pub def: &'a Arc<ModelDef>,
                    pub force_indexes: Vec<(String, String)>,
                    pub config: &'a ConfigDef,
                    pub version_col: CompactString,
                    pub is_mysql_str: &'a str,
                    pub unified_group: &'a UnifiedGroup,
                    pub unified_groups: &'a [UnifiedGroup],
                    pub unified_filter_group: &'a str,
                }

                let tpl = GroupBaseTableTemplate {
                    db,
                    group_name,
                    mod_name,
                    model_name,
                    pascal_name: &model_name.to_pascal(),
                    table_name: &table_name,
                    def,
                    force_indexes,
                    config,
                    version_col: ConfigDef::version(),
                    is_mysql_str: if is_mysql_mode() { "true" } else { "false" },
                    unified_group,
                    unified_groups,
                    unified_filter_group: filter_unified_map
                        .get(&(group_name.clone(), model_name.clone()))
                        .unwrap(),
                };
                let ret = tpl.render()?;
                if SEPARATED_BASE_FILES {
                    let file_path = model_group_base_dir.join(format!("_{}.rs", mod_name));
                    remove_files.remove(file_path.as_os_str());
                    fs_write(file_path, format!("{}{}", OVERWRITTEN_MSG, ret))?;
                } else {
                    base_output.push_str(&format!("pub mod _{} {{\n{}}}\n", mod_name, ret));
                }
            }
        }

        let file_path = model_models_dir.join(format!("{}.rs", group_name.to_snake()));
        remove_files.remove(file_path.as_os_str());
        let concrete_models: IndexMap<&String, &Arc<ModelDef>> =
            defs.iter().filter(|(_k, v)| !v.abstract_mode).collect();

        #[derive(Template)]
        #[template(path = "db/base_repositories/src/group.rs", escape = "none")]
        struct GroupTemplate<'a> {
            pub db: &'a str,
            pub group_name: &'a str,
            pub mod_names: &'a BTreeSet<String>,
            pub unified_names: &'a BTreeSet<(String, String)>,
            pub models: IndexMap<&'a String, &'a Arc<ModelDef>>,
            pub config: &'a ConfigDef,
            pub base_output: String,
        }

        let tpl = GroupTemplate {
            db,
            group_name,
            mod_names: &mod_names,
            unified_names: &unified_names,
            models: concrete_models,
            config,
            base_output,
        };
        fs_write(file_path, tpl.render()?)?;
    }
    Ok(())
}

/// モデル 1 件分のエンティティクレート名 (例: common__common_m00)
pub fn entity_crate_name(group_name: &str, mod_name: &str) -> String {
    format!("{}__{}", group_name.to_snake(), mod_name)
}

/// エンティティクレートの雛形 (Cargo.toml / lib.rs / モジュールツリー) を生成する。
///
/// 生成コードは repositories/<group>/<model>.rs と impl_domain/<group>/... の
/// パスをそのまま参照するため、親クレートと同じモジュール階層を再現する。
#[allow(clippy::too_many_arguments)]
fn write_entity_crate_skeleton(
    entity_dir: &Path,
    db: &str,
    config: &ConfigDef,
    group_name: &str,
    mod_name: &str,
    act_as_session: bool,
    unified_name: &str,
    unified_filter_name: &str,
    force: bool,
    remove_files: &mut HashSet<OsString>,
) -> Result<()> {
    let file_path = entity_dir.join("Cargo.toml");
    remove_files.remove(file_path.as_os_str());
    let mut content = if force || !file_path.exists() {
        #[derive(Template)]
        #[template(path = "db/entities/_Cargo.toml", escape = "none")]
        struct Template<'a> {
            db: &'a str,
            unified_name: &'a str,
            act_as_session: bool,
        }
        Template {
            db,
            unified_name: &entity_crate_name(group_name, mod_name),
            act_as_session,
        }
        .render()?
    } else {
        fs::read_to_string(&file_path)?.replace("\r\n", "\n")
    };
    let reg = Regex::new(r"(?m)^_base_repo_\w+\s*=.+\n")?;
    content = reg.replace_all(&content, "").into_owned();
    let reg = Regex::new(r"(?m)^_base_filter_\w+\s*=.+\n")?;
    content = reg.replace_all(&content, "").into_owned();
    // 依存はこのモデルが属する unified group の 2 クレートだけに絞る。
    // 全 base_repositories に依存させると、最も重いクレートのコンパイルが終わるまで
    // エンティティクレートが 1 つも開始できず、パイプラインが働かなくなる。
    content = content.replace(
        "[dependencies]",
        &format!(
            "[dependencies]\n_base_filter_{}_{} = {{ path = \"../../base_filters/{}\" }}",
            db.to_snake(),
            unified_filter_name,
            unified_filter_name
        ),
    );
    content = content.replace(
        "[dependencies]",
        &format!(
            "[dependencies]\n_base_repo_{}_{} = {{ path = \"../../base_repositories/{}\" }}",
            db.to_snake(),
            unified_name,
            unified_name
        ),
    );
    fs_write(file_path, &*content)?;

    let src_dir = entity_dir.join("src");
    let file_path = src_dir.join("lib.rs");
    remove_files.remove(file_path.as_os_str());
    if force || !file_path.exists() {
        #[derive(Template)]
        #[template(path = "db/entities/src/lib.rs", escape = "none")]
        struct LibTemplate<'a> {
            config: &'a ConfigDef,
        }
        fs_write(file_path, LibTemplate { config }.render()?)?;
    }

    let group_mod = format!("{}\npub mod {};\n", OVERWRITTEN_MSG, group_name.to_snake());
    let model_mod = format!("{}\npub mod {};\n", OVERWRITTEN_MSG, mod_name);
    // separated-base-files では _base 配下がモデルごとのファイルになる
    let impl_group_mod = if SEPARATED_BASE_FILES {
        format!(
            "{}\npub mod _base {{\n    pub mod _{};\n}}\npub mod {};\n",
            OVERWRITTEN_MSG, mod_name, mod_name
        )
    } else {
        format!("{}\npub mod _base;\npub mod {};\n", OVERWRITTEN_MSG, mod_name)
    };

    for (path, body) in [
        (src_dir.join("repositories.rs"), &group_mod),
        (
            src_dir
                .join("repositories")
                .join(format!("{}.rs", group_name.to_snake())),
            &model_mod,
        ),
        (src_dir.join("impl_domain.rs"), &group_mod),
        (
            src_dir
                .join("impl_domain")
                .join(format!("{}.rs", group_name.to_snake())),
            &impl_group_mod,
        ),
    ] {
        remove_files.remove(path.as_os_str());
        fs_write(path, body.as_str())?;
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
pub fn write_group_files(
    db_repositories_dir: &Path,
    db_entities_dir: &Path,
    db: &str,
    config: &ConfigDef,
    group: &str,
    groups: &GroupsDef,
    unified_groups: &[UnifiedGroup],
    unified_joinable_groups: &[UnifiedGroup],
    force: bool,
    exclude_from_domain: bool,
    remove_files: &mut HashSet<OsString>,
) -> Result<()> {
    let base_dir = db_repositories_dir.join(group.to_snake());
    let file_path = base_dir.join("Cargo.toml");
    remove_files.remove(file_path.as_os_str());
    let act_as_session = groups
        .values()
        .any(|g| g.values().any(|m| m.act_as_session()));
    let mut content = if force || !file_path.exists() {
        #[derive(Template)]
        #[template(path = "db/repositories/_Cargo.toml", escape = "none")]
        struct Template<'a> {
            db: &'a str,
            group: &'a str,
            act_as_session: bool,
        }
        Template {
            db,
            group,
            act_as_session,
        }
        .render()?
    } else {
        fs::read_to_string(&file_path)?.replace("\r\n", "\n")
    };
    let reg = Regex::new(r"(?m)^_base_repo_\w+\s*=.+\n")?;
    content = reg.replace_all(&content, "").into_owned();
    let reg = Regex::new(r"(?m)^_base_filter_\w+\s*=.+\n")?;
    content = reg.replace_all(&content, "").into_owned();
    for group in unified_joinable_groups.iter().rev() {
        let db = &db.to_snake();
        let group = &group.unified_name();
        content = content.replace(
            "[dependencies]",
            &format!(
                "[dependencies]\n_base_repo_{}_{} = {{ path = \"../../base_repositories/{}\" }}",
                db, group, group
            ),
        );
    }
    for group in unified_groups.iter().rev() {
        let db = &db.to_snake();
        let group = &group.unified_name();
        content = content.replace(
            "[dependencies]",
            &format!(
                "[dependencies]\n_base_filter_{}_{} = {{ path = \"../../base_filters/{}\" }}",
                db, group, group
            ),
        );
    }
    // モデルごとのエンティティクレートへの依存
    let reg = Regex::new(r"(?m)^_entity_\w+\s*=.+\n")?;
    content = reg.replace_all(&content, "").into_owned();
    for (group_name, defs) in groups.iter().rev() {
        for (_, def) in defs.iter().rev() {
            if def.abstract_mode || exclude_from_domain {
                continue;
            }
            let name = entity_crate_name(group_name, &def.mod_name());
            content = content.replace(
                "[dependencies]",
                &format!(
                    "[dependencies]\n_entity_{}_{} = {{ path = \"../../entities/{}\" }}",
                    db.to_snake(),
                    name,
                    name
                ),
            );
        }
    }
    fs_write(file_path, &*content)?;

    let src_dir = base_dir.join("src");
    let file_path = src_dir.join("lib.rs");
    remove_files.remove(file_path.as_os_str());
    if force || !file_path.exists() {
        #[derive(Template)]
        #[template(path = "db/repositories/src/lib.rs", escape = "none")]
        struct LibTemplate<'a> {
            pub config: &'a ConfigDef,
        }

        let tpl = LibTemplate { config };
        fs_write(file_path, tpl.render()?)?;
    }

    #[derive(Template)]
    #[template(path = "db/repositories/src/repositories.rs", escape = "none")]
    struct RepositoriesTemplate<'a> {
        pub groups: &'a GroupsDef,
    }

    let file_path = src_dir.join("repositories.rs");
    remove_files.remove(file_path.as_os_str());
    let tpl = RepositoriesTemplate { groups };
    fs_write(file_path, tpl.render()?)?;

    if !exclude_from_domain {
        impl_domain::write_impl_domain_rs(&src_dir, db, group, groups, force, remove_files)?;
    }
    let model_models_dir = src_dir.join("repositories");
    let impl_domain_dir = src_dir.join("impl_domain");
    for (group_name, defs) in groups {
        let mod_names: BTreeSet<String> = defs
            .iter()
            .filter(|(_, d)| !d.abstract_mode)
            .map(|(_, d)| d.mod_name())
            .collect();
        let unified_names: BTreeSet<(String, String)> = defs
            .iter()
            .filter(|(_, d)| !d.abstract_mode)
            .map(|(model_name, d)| {
                let u = UnifiedGroup::unified_name_from_rel(
                    unified_joinable_groups,
                    &[group_name.to_string(), model_name.to_string()],
                );
                (u, d.mod_name())
            })
            .collect();
        let entities_mod_names: BTreeSet<(String, &String)> = defs
            .iter()
            .filter(|(_, d)| !d.abstract_mode)
            .map(|(model_name, def)| (def.mod_name(), model_name))
            .collect();

        let file_path = model_models_dir.join(format!("{}.rs", group_name.to_snake()));
        remove_files.remove(file_path.as_os_str());

        #[derive(Template)]
        #[template(path = "db/repositories/src/group.rs", escape = "none")]
        struct GroupTemplate<'a> {
            pub db: &'a str,
            pub group_name: &'a str,
            pub mod_names: &'a BTreeSet<String>,
            pub unified_names: &'a BTreeSet<(String, String)>,
            pub config: &'a ConfigDef,
        }

        let tpl = GroupTemplate {
            db,
            group_name,
            mod_names: &mod_names,
            unified_names: &unified_names,
            config,
        };
        fs_write(file_path, tpl.render()?)?;

        if !exclude_from_domain {
            impl_domain::write_group_rs(
                &impl_domain_dir,
                db,
                group_name,
                &entities_mod_names,
                force,
                remove_files,
            )?;
        }

        let model_group_dir = model_models_dir.join(group_name.to_snake());
        for (model_name, def) in defs {
            let mod_name = def.mod_name();
            let mod_name = &mod_name;
            let unified = unified_joinable_groups.iter().find(|v| {
                v.nodes
                    .contains_key(&(group_name.into(), model_name.into()))
            });
            let unified_name = unified.unwrap().unified_name();
            let unified_filter_group = &UnifiedGroup::unified_name_from_rel(
                unified_groups,
                &[group_name.to_string(), model_name.to_string()],
            );
            if !def.abstract_mode {
                // 生成コードの大半 (impl_domain) はモデル単位のクレートへ切り出す。
                // 1 クレートが巨大化して rustc のフロントエンドが直列化するのを避ける。
                let entity_dir =
                    db_entities_dir.join(entity_crate_name(group_name, mod_name));
                let entity_src_dir = entity_dir.join("src");
                if !exclude_from_domain {
                    write_entity_crate_skeleton(
                        &entity_dir,
                        db,
                        config,
                        group_name,
                        mod_name,
                        act_as_session,
                        &unified_name,
                        unified_filter_group,
                        force,
                        remove_files,
                    )?;
                }
                let model_group_dir = if exclude_from_domain {
                    model_group_dir.clone()
                } else {
                    entity_src_dir
                        .join("repositories")
                        .join(group_name.to_snake())
                };
                let file_path = model_group_dir.join(format!("{}.rs", mod_name));
                remove_files.remove(file_path.as_os_str());
                if force || !file_path.exists() {
                    #[derive(Template)]
                    #[template(path = "db/repositories/src/group/table.rs", escape = "none")]
                    struct GroupTableTemplate<'a> {
                        pub db: &'a str,
                        pub group_name: &'a str,
                        pub mod_name: &'a str,
                        pub pascal_name: &'a str,
                        pub id_name: &'a str,
                        pub def: &'a Arc<ModelDef>,
                        pub config: &'a ConfigDef,
                        pub unified_name: String,
                    }

                    let tpl = GroupTableTemplate {
                        db,
                        group_name,
                        mod_name,
                        pascal_name: &model_name.to_pascal(),
                        id_name: &to_id_name(model_name),
                        def,
                        config,
                        unified_name,
                    };
                    fs_write(file_path, tpl.render()?)?;
                }

                let mut force_indexes = Vec::new();
                if is_mysql_mode() {
                    let (_, _, idx_map) = crate::migration_generator::make_table_def(def, config)?;
                    for (index_name, index_def) in &def.merged_indexes {
                        for (force_index_name, force_index_def) in &index_def.force_index_on {
                            let force_index_def = force_index_def.clone().unwrap_or_default();
                            let includes = force_index_def
                                .includes
                                .unwrap_or(StringOrArray::One(force_index_name.clone()));
                            let mut cond: Vec<_> = includes
                                .to_vec()
                                .iter()
                                .map(|v| format!("filter_digest.contains({:?})", v))
                                .collect();
                            let excludes = force_index_def
                                .excludes
                                .unwrap_or(StringOrArray::Many(vec![]));
                            for v in excludes.to_vec() {
                                cond.push(format!("!filter_digest.contains({:?})", v));
                            }
                            let idx = idx_map.get(index_name).unwrap();
                            let idx = format!("{:?}", filters::_to_db_col(idx, true));
                            force_indexes.push((cond.join(" && "), idx));
                        }
                    }
                }

                if !exclude_from_domain {
                    let entity_impl_dir = entity_src_dir.join("impl_domain");
                    let output = impl_domain::write_entity(
                        &entity_impl_dir,
                        db,
                        config,
                        group_name,
                        mod_name,
                        force,
                        model_name,
                        def,
                        unified_filter_group,
                        remove_files,
                    )?;
                    if !SEPARATED_BASE_FILES {
                        let file_path = entity_impl_dir
                            .join(group_name.to_snake())
                            .join("_base.rs");
                        remove_files.remove(file_path.as_os_str());
                        fs_write(file_path, format!("{}{}", OVERWRITTEN_MSG, output))?;
                    }
                }
            }
        }
    }
    Ok(())
}
