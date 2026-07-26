use async_trait::async_trait;
#[allow(unused_imports)]
use db::misc::{Updater as _, ToJsonRawValue as _};
#[allow(unused_imports)]
use domain::models::ToRawValue as _;
#[allow(unused_imports)]
use domain::repository::@{ db|snake|ident }@::@{ group_name|snake|ident }@::_base::_@{ mod_name }@::{self, *};
use domain::repository::@{ db|snake|ident }@::@{ group_name|snake|ident }@::@{ mod_name|ident }@::*;
#[allow(unused_imports)]
use senax_common::types::geo_point::ToGeoPoint as _;
#[allow(unused_imports)]
use senax_common::types::point::ToPoint as _;
#[allow(unused_imports)]
use std::ops::{Deref as _, DerefMut as _};
#[allow(unused_imports)]
use domain::models::@{ db|snake|ident }@ as _model_;
@%- for (name, rel_def) in def.belongs_to_outer_db(Joinable::Filter) %@
#[allow(unused_imports)]
use domain::models::@{ rel_def.db()|snake|ident }@ as _@{ rel_def.db()|snake }@_model_;
@%- endfor %@

use crate::repositories::@{ group_name|snake|ident }@::@{ mod_name|ident }@::*;
#[allow(unused_imports)]
use _base_filter_@{ db|snake }@_@{ unified_filter_group }@ as _base_filter_;

#[derive(derive_new::new, Clone)]
pub struct @{ pascal_name }@RepositoryImpl {
    _conn: std::sync::Arc<tokio::sync::Mutex<db::DbConn>>,
}

#[allow(clippy::needless_update)]
fn updater_from_factory(_v: domain::repository::@{ db|snake|ident }@::@{ group_name|snake|ident }@::@{ mod_name|ident }@::@{ pascal_name }@Factory) -> _@{ pascal_name }@Updater {
    _@{ pascal_name }@Updater {
        _data: ::db::models::@{ group_name|snake|ident }@::@{ mod_name|ident }@::Data {
@{ def.for_factory()|fmt_join("            {ident}: _v.{ident}{convert_domain_factory}{convert_from_entity},", "\n") }@
            ..Default::default()
        },
        _update: Default::default(),
        _filter_flag: Default::default(),
        _is_new: true,
        _do_delete: false,
        _upsert: false,
        _is_loaded: true,
        _op: Default::default(),
@{- def.relations_one(Joinable::Join, false)|fmt_rel_join("\n        {rel_name}: None,", "") }@
@{- def.relations_many(Joinable::Join, false)|fmt_rel_join("\n        {rel_name}: None,", "") }@
@{- def.relations_belonging(Joinable::Join, false)|fmt_rel_join("\n        {rel_name}: None,", "") }@
@{- def.relations_belonging_outer_db(Joinable::Join, false)|fmt_rel_outer_db_join("\n        {rel_name}: None,", "") }@
    }
}

#[allow(clippy::clone_on_copy)]
#[async_trait]
impl _@{ pascal_name }@Repository for @{ pascal_name }@RepositoryImpl {
    @%- if !def.disable_update() %@
    fn find(&self, id: @{ def.primaries()|fmt_join_with_paren("{domain_outer_owned}", ", ") }@) -> Box<dyn _@{ pascal_name }@RepositoryFindBuilder> {
        struct V {
            conn: std::sync::Arc<tokio::sync::Mutex<db::DbConn>>,
            id: @{ def.primaries()|fmt_join_with_paren("{domain_outer_owned}", ", ") }@,
            filter: Option<Filter_>,
            filter_flag: std::collections::BTreeMap<&'static str, Filter_>,
            @%- if def.is_soft_delete() %@
            with_trashed: bool,
            @%- endif %@
            joiner: Option<Box<Joiner_>>,
        }
        #[allow(unused_imports)]
        use _@{ pascal_name }@RepositoryFindBuilder as _RepositoryFindBuilder;
        #[async_trait]
        impl _@{ pascal_name }@RepositoryFindBuilder for V {
            async fn query_for_update(self: Box<Self>) -> anyhow::Result<Box<dyn @{ pascal_name }@Updater>> {
                let mut conn = self.conn.lock().await;
                let conn = conn.deref_mut();
                #[allow(unused_mut)]
                @%- if def.is_soft_delete() %@
                let obj = if self.with_trashed {
                    _repo_::find_for_update_with_trashed(conn, @{ def.primaries()|fmt_join_with_paren2("self.id{convert_from_entity}", "self.id.{index}{convert_from_entity}", ", ") }@, self.joiner, self.filter, Some(self.filter_flag)).await?
                } else {
                    _repo_::find_for_update(conn, @{ def.primaries()|fmt_join_with_paren2("self.id{convert_from_entity}", "self.id.{index}{convert_from_entity}", ", ") }@, self.joiner, self.filter, Some(self.filter_flag)).await?
                };
                @%- else %@
                let obj = _repo_::find_for_update(conn, @{ def.primaries()|fmt_join_with_paren2("self.id{convert_from_entity}", "self.id.{index}{convert_from_entity}", ", ") }@, self.joiner, self.filter, Some(self.filter_flag)).await?;
                @%- endif %@
                Ok(Box::new(obj) as Box<dyn @{ pascal_name }@Updater>)
            }
            async fn query(self: Box<Self>) -> anyhow::Result<Option<Box<dyn @{ pascal_name }@>>> {
                let mut conn = self.conn.lock().await;
                let conn = conn.deref_mut();
                @%- if def.is_soft_delete() %@
                let obj = if self.with_trashed {
                    _repo_::find_optional_with_trashed(conn, @{ def.primaries()|fmt_join_with_paren2("self.id{convert_from_entity}", "self.id.{index}{convert_from_entity}", ", ") }@, self.joiner, self.filter, Some(self.filter_flag)).await?
                } else {
                    _repo_::find_optional(conn, @{ def.primaries()|fmt_join_with_paren2("self.id{convert_from_entity}", "self.id.{index}{convert_from_entity}", ", ") }@, self.joiner, self.filter, Some(self.filter_flag)).await?
                };
                @%- else %@
                let obj = _repo_::find_optional(conn, @{ def.primaries()|fmt_join_with_paren2("self.id{convert_from_entity}", "self.id.{index}{convert_from_entity}", ", ") }@, self.joiner, self.filter, Some(self.filter_flag)).await?;
                @%- endif %@
                if let Some(obj) = obj {
                    Ok(Some(Box::new(obj) as Box<dyn @{ pascal_name }@>))
                } else {
                    Ok(None)
                }
            }
            fn filter(mut self: Box<Self>, filter: Filter_) -> Box<dyn _RepositoryFindBuilder> {
                self.filter = Some(filter);
                self
            }
            fn with_filter_flag(mut self: Box<Self>, name: &'static str, filter_flag: Filter_) -> Box<dyn _RepositoryFindBuilder> {
                self.filter_flag.insert(name, filter_flag);
                self
            }
            fn with_filter_flag_when(self: Box<Self>, condition: bool, name: &'static str, filter_flag: Filter_) -> Box<dyn _RepositoryFindBuilder> {
                if condition {
                    self.with_filter_flag(name, filter_flag)
                } else {
                    self
                }
            }
            @%- if def.is_soft_delete() %@
            fn with_trashed(mut self: Box<Self>, mode: bool) -> Box<dyn _RepositoryFindBuilder> {
                self.with_trashed = mode;
                self
            }
            @%- endif %@
            fn join(mut self: Box<Self>, joiner: Option<Box<Joiner_>>) -> Box<dyn _RepositoryFindBuilder> {
                self.joiner = Joiner_::merge(self.joiner, joiner);
                self
            }
        }
        Box::new(V {
            conn: self._conn.clone(),
            id,
            filter: None,
            filter_flag: Default::default(),
            @%- if def.is_soft_delete() %@
            with_trashed: false,
            @%- endif %@
            joiner: None,
        })
    }
    @%- endif %@
    async fn query_virtual_row(&self, obj: &Box<dyn @{ pascal_name }@Updater>, filter_flag: Filter_) -> anyhow::Result<bool> {
        let Some(obj) = (obj.deref() as &dyn std::any::Any).downcast_ref::<_@{ pascal_name }@Updater>() else {
            panic!("Only _@{ pascal_name }@Updater is accepted.");
        };
        use domain::models::Check_ as _;
        if let Ok(flag) = filter_flag.check(obj) {
            return Ok(flag)
        }
        let mut filters = std::collections::BTreeMap::new();
        filters.insert("flag", filter_flag);
        let result = _repo_::select_virtual_row(self._conn.lock().await.deref_mut(), obj, filters).await?;
        Ok(*result.get("flag").unwrap())
    }
    fn convert_factory(&self, factory: @{ pascal_name }@Factory) -> Box<dyn @{ pascal_name }@Updater> {
        Box::new(updater_from_factory(factory))
    }
    #[allow(unused_mut)]
    async fn save(&self, obj: Box<dyn @{ pascal_name }@Updater>) -> anyhow::Result<Option<Box<dyn @{ pascal_name }@>>> {
        let Ok(obj) = (obj as Box<dyn std::any::Any>).downcast::<_@{ pascal_name }@Updater>() else {
            panic!("Only _@{ pascal_name }@Updater is accepted.");
        };
        Ok(_repo_::save(self._conn.lock().await.deref_mut(), *obj).await?.map(|v| Box::new(v) as Box<dyn @{ pascal_name }@>))
    }
    @%- if !def.disable_update() %@
    async fn import(&self, list: Vec<Box<dyn @{ pascal_name }@Updater>>, option: Option<domain::models::ImportOption>) -> anyhow::Result<()> {
        let list = list.into_iter().map(|obj| {
            let Ok(obj) = (obj as Box<dyn std::any::Any>).downcast::<_@{ pascal_name }@Updater>() else {
                panic!("Only _@{ pascal_name }@Updater is accepted.");
            };
            *obj
        }).collect();
        let option = option.unwrap_or_default();
        if option.replace.unwrap_or_default() {
            _repo_::bulk_replace(self._conn.lock().await.deref_mut(), list).await?;
        } else if option.overwrite.unwrap_or_default() {
            _repo_::bulk_overwrite(self._conn.lock().await.deref_mut(), list).await?;
        } else {
            _repo_::bulk_insert(self._conn.lock().await.deref_mut(), list, option.ignore.unwrap_or_default()).await?;
        }
        Ok(())
    }
    @%- endif %@
    @%- if def.enable_delayed_insert() %@
    async fn delayed_insert(&self, obj: Box<dyn @{ pascal_name }@Updater>) -> anyhow::Result<()> {
        let Ok(obj) = (obj as Box<dyn std::any::Any>).downcast::<_@{ pascal_name }@Updater>() else {
            panic!("Only _@{ pascal_name }@Updater is accepted.");
        };
        _repo_::delayed_insert(self._conn.lock().await.deref_mut(), *obj).await?;
        Ok(())
    }
    @%- endif %@
    @%- if !def.disable_delete() %@
    async fn delete(&self, obj: Box<dyn @{ pascal_name }@Updater>) -> anyhow::Result<()> {
        let Ok(obj) = (obj as Box<dyn std::any::Any>).downcast::<_@{ pascal_name }@Updater>() else {
            panic!("Only _@{ pascal_name }@Updater is accepted.");
        };
        _repo_::delete(self._conn.lock().await.deref_mut(), *obj).await
    }
    @%- if def.primaries().len() == 1 %@
    async fn delete_by_ids(&self, ids: &[@{ def.primaries()|fmt_join_with_paren("{domain_outer_owned}", ", ") }@]) -> anyhow::Result<u64> {
        _repo_::delete_by_ids(self._conn.lock().await.deref_mut(), ids.iter().map(|v| @{ def.primaries()|fmt_join_with_paren2("v{convert_from_entity}", "v.{index}{convert_from_entity}", ", ") }@)).await
    }
    @%- endif %@
    async fn delete_all(&self) -> anyhow::Result<()> {
        _repo_::query().delete(self._conn.lock().await.deref_mut()).await?;
        Ok(())
    }
    @%- endif %@
    @%- if def.act_as_job_queue() %@
    async fn fetch(&self, limit: usize) -> anyhow::Result<Vec<Box<dyn @{ pascal_name }@Updater>>> {
        let list = _repo_::query().order_by(order!(@{ def.primaries()|fmt_join_with_paren("{raw_name}", ", ") }@)).limit(limit).skip_locked().select_for_update(self._conn.lock().await.deref_mut()).await?;
        Ok(list.into_iter().map(|v| Box::new(v) as Box<dyn @{ pascal_name }@Updater>).collect())
    }
    @%- endif %@
    @%- for (selector, selector_def) in def.selectors %@
    fn @{ selector|ident }@(&self) -> Box<dyn @{ pascal_name }@Repository@{ selector|pascal }@Builder> {
        struct V {
            conn: std::sync::Arc<tokio::sync::Mutex<db::DbConn>>,
            selector_filter: Option<_@{ mod_name }@::@{ pascal_name }@Query@{ selector|pascal }@Filter>,
            extra_filter: Option<Filter_>,
            filter_flag: std::collections::BTreeMap<&'static str, Filter_>,
            @%- if def.is_soft_delete() %@
            with_trashed: bool,
            @%- endif %@
            joiner: Option<Box<Joiner_>>,
        }
        impl V {
            fn _query(
                selector_filter: Option<_@{ mod_name }@::@{ pascal_name }@Query@{ selector|pascal }@Filter>,
                extra_filter: Option<Filter_>,
                filter_flag: std::collections::BTreeMap<&'static str, Filter_>,
                @%- if def.is_soft_delete() %@
                with_trashed: bool,
                @%- endif %@
                joiner: Option<Box<Joiner_>>,
            ) -> anyhow::Result<base_repository::repositories::@{ group_name|snake|ident }@::_base::_@{ mod_name }@::QueryBuilder> {
                let mut query = _repo_::query();
                let mut fltr = if let Some(filter) = selector_filter {
                    _filter_@{ selector }@(&filter)?
                } else {
                    filter!()
                };
                if let Some(filter) = extra_filter {
                    fltr = fltr.and(filter);
                }
                query = query.filter(fltr);
                query = query.join(joiner);
                query = query.with_filter_flag(filter_flag);
                @%- if def.is_soft_delete() %@
                query = query.when(with_trashed, |v| v.with_trashed());
                @%- endif %@
                Ok(query)
            }
        }
        #[allow(unused_imports)]
        use @{ pascal_name }@Repository@{ selector|pascal }@Builder as _Repository@{ selector|pascal }@Builder;
        #[async_trait]
        impl @{ pascal_name }@Repository@{ selector|pascal }@Builder for V {
            async fn query_for_update(self: Box<Self>) -> anyhow::Result<Vec<Box<dyn @{ pascal_name }@Updater>>> {
                let mut conn = self.conn.lock().await;
                let conn = conn.deref_mut();
                let query = Self::_query(self.selector_filter, self.extra_filter, self.filter_flag, @% if def.is_soft_delete() %@self.with_trashed, @% endif %@self.joiner)?;
                Ok(query.select_for_update(conn).await?.into_iter().map(|v| Box::new(v) as Box<dyn @{ pascal_name }@Updater>).collect())
            }
            async fn query(self: Box<Self>) -> anyhow::Result<Vec<Box<dyn @{ pascal_name }@>>> {
                let mut conn = self.conn.lock().await;
                let conn = conn.deref_mut();
                let query = Self::_query(self.selector_filter, self.extra_filter, self.filter_flag, @% if def.is_soft_delete() %@self.with_trashed, @% endif %@self.joiner)?;
                Ok(query.select(conn).await?.into_iter().map(|v| Box::new(v) as Box<dyn @{ pascal_name }@>).collect())
            }
            async fn count(self: Box<Self>) -> anyhow::Result<i64> {
                let mut conn = self.conn.lock().await;
                let conn = conn.deref_mut();
                let query = Self::_query(self.selector_filter, self.extra_filter, Default::default(), @% if def.is_soft_delete() %@self.with_trashed, @% endif %@None)?;
                Ok(query.count(conn).await?)
            }
            fn selector_filter(mut self: Box<Self>, filter: _@{ mod_name }@::@{ pascal_name }@Query@{ selector|pascal }@Filter) -> Box<dyn _Repository@{ selector|pascal }@Builder> {
                self.selector_filter = Some(filter);
                self
            }
            fn extra_filter(mut self: Box<Self>, filter: Filter_) -> Box<dyn _Repository@{ selector|pascal }@Builder> { self.extra_filter = Some(filter); self }
            fn with_filter_flag(mut self: Box<Self>, name: &'static str, filter: Filter_) -> Box<dyn _Repository@{ selector|pascal }@Builder> { self.filter_flag.insert(name, filter); self }
            fn with_filter_flag_when(self: Box<Self>, condition: bool, name: &'static str, filter: Filter_) -> Box<dyn _Repository@{ selector|pascal }@Builder> {
                if condition {
                    self.with_filter_flag(name, filter)
                } else {
                    self
                }
            }
            @%- if def.is_soft_delete() %@
            fn with_trashed(mut self: Box<Self>, mode: bool) -> Box<dyn _Repository@{ selector|pascal }@Builder> { self.with_trashed = mode; self  }
            @%- endif %@
            fn join(mut self: Box<Self>, joiner: Option<Box<Joiner_>>) -> Box<dyn _Repository@{ selector|pascal }@Builder>  {
                self.joiner = Joiner_::merge(self.joiner, joiner);
                self
            }
        }
        Box::new(V {
            conn: self._conn.clone(),
            selector_filter: None,
            extra_filter: None,
            filter_flag: Default::default(),
            @%- if def.is_soft_delete() %@
            with_trashed: false,
            @%- endif %@
            joiner: None,
        })
    }
    @%- endfor %@
}
@%- for (selector, selector_def) in def.selectors %@
@%- for filter_map in selector_def.nested_filters(selector, def) %@
#[allow(unused_variables)]
#[allow(unused_mut)]
fn _filter@{ filter_map.suffix }@(filter: &_@{ mod_name }@::@{ pascal_name }@Query@{ selector|pascal }@@{ filter_map.pascal_name }@Filter) -> anyhow::Result<_base_filter_::repositories::@{ filter_map.model_group()|snake|ident }@::_base::_@{ filter_map.model_name()|snake }@::Filter_> {
    #[allow(unused_imports)]
    @%- if config.exclude_from_domain %@
    use crate::repository::@{ filter_map.model_group()|snake|ident }@::@{ filter_map.model_name()|snake|ident }@::filter;
    @%- else %@
    use domain::repository::@{ filter_map.db()|snake|ident }@::@{ filter_map.model_group()|snake|ident }@::@{ filter_map.model_name()|snake|ident }@::filter;
    @%- endif %@
    #[allow(unused_imports)]
    use anyhow::Context;
    let mut fltr = filter!();
    @%- for (filter, filter_def) in filter_map.filters %@
    @{- filter_def.db_str(filter, filter_map.model, filter_map.suffix) }@
    @%- endfor %@
    if let Some(_and) = &filter._and {
        let mut filters = filter!();
        for f in _and {
            filters = filters.and(_filter@{ filter_map.suffix }@(f)?);
        }
        fltr = fltr.and(filters);
    }
    if let Some(_or) = &filter._or {
        let mut filters = filter!();
        for f in _or {
            filters = filters.or(_filter@{ filter_map.suffix }@(f)?);
        }
        fltr = fltr.and(filters);
    }
    Ok(fltr)
}
@%- endfor %@
@%- endfor %@

#[allow(clippy::clone_on_copy)]
#[async_trait]
impl _@{ pascal_name }@QueryService for @{ pascal_name }@RepositoryImpl {
    @%- if def.enable_all_rows_cache() && !def.enable_filtered_rows_cache() %@
    async fn all(&self) -> anyhow::Result<Box<dyn domain::models::EntityIterator<dyn @{ pascal_name }@>>> {
        struct V(std::sync::Arc<Vec<_@{ pascal_name }@Cache>>);
        impl domain::models::EntityIterator<dyn @{ pascal_name }@> for V {
            fn iter(&self) -> Box<dyn Iterator<Item = &(dyn @{ pascal_name }@ + 'static)> + '_> {
                Box::new(self.0.iter().map(|v| v as &dyn @{ pascal_name }@))
            }
            fn into_iter(self) -> Box<dyn Iterator<Item = Box<dyn @{ pascal_name }@>>> {
                Box::new(Vec::clone(&self.0).into_iter().map(|v| Box::new(v) as Box<dyn @{ pascal_name }@>))
            }
        }
        Ok(Box::new(V(_repo_::find_all_from_cache(self._conn.lock().await.deref(), None).await?)))
    }
    @%- endif %@
    @%- for (selector, selector_def) in def.selectors %@
    fn @{ selector|ident }@(&self) -> Box<dyn @{ pascal_name }@Query@{ selector|pascal }@Builder> {
        struct V {
            conn: std::sync::Arc<tokio::sync::Mutex<db::DbConn>>,
            selector_filter: Option<_@{ mod_name }@::@{ pascal_name }@Query@{ selector|pascal }@Filter>,
            extra_filter: Option<Filter_>,
            filter_flag: std::collections::BTreeMap<&'static str, Filter_>,
            cursor: Option<_@{ mod_name }@::@{ pascal_name }@Query@{ selector|pascal }@Cursor>,
            order: Option<_@{ mod_name }@::@{ pascal_name }@Query@{ selector|pascal }@Order>,
            @%- if def.has_free_order() %@
            order_by_fields: Vec<_@{ mod_name }@::@{ pascal_name }@OrderBy>,
            @%- endif %@
            reverse: bool,
            limit: usize,
            offset: usize,
            @%- if def.is_soft_delete() %@
            with_trashed: bool,
            @%- endif %@
            joiner: Option<Box<Joiner_>>,
        }
        #[allow(unused_mut)]
        #[allow(unused_variables)]
        #[allow(clippy::match_single_binding)]
        fn _cursor(mut fltr: _base_filter_::repositories::@{ group_name|snake|ident }@::_base::_@{ mod_name }@::Filter_, cursor: &@{ pascal_name }@Query@{ selector|pascal }@Cursor) -> anyhow::Result<_base_filter_::repositories::@{ group_name|snake|ident }@::_base::_@{ mod_name }@::Filter_> {
            @%- if !selector_def.orders.is_empty() %@
            match cursor {
                @%- for (cursor, cursor_def) in selector_def.orders %@
                @{ pascal_name }@Query@{ selector|pascal }@Cursor::@{ cursor|pascal }@(c) => {
                    match c {
                        @{- cursor_def.db_str() }@
                    }
                }
                @%- endfor %@
            }
            @%- endif %@
            Ok(fltr)
        }
        @%- if def.has_free_order() %@
        fn _order_by_fields(list: &[_@{ mod_name }@::@{ pascal_name }@OrderBy]) -> Vec<_@{ mod_name }@::Order_> {
            list.iter()
                .map(|o| {
                    let col = match o.field {
                        @%- for (name, col) in def.sortable_fields() %@
                        _@{ mod_name }@::@{ pascal_name }@SortField::@{ name|ident }@ => _@{ mod_name }@::Col_::@{ name|ident }@,
                        @%- endfor %@
                    };
                    match o.direction {
                        domain::models::SortDirection::Asc => _@{ mod_name }@::Order_::Asc(col),
                        domain::models::SortDirection::Desc => _@{ mod_name }@::Order_::Desc(col),
                    }
                })
                .collect()
        }
        @%- endif %@
        #[allow(unused_imports)]
        use @{ pascal_name }@Query@{ selector|pascal }@Builder as _Query@{ selector|pascal }@Builder;
        #[async_trait]
        #[allow(clippy::if_same_then_else)]
        impl @{ pascal_name }@Query@{ selector|pascal }@Builder for V {
            async fn query(self: Box<Self>) -> anyhow::Result<Vec<Box<dyn @{ pascal_name }@>>> {
                let mut conn = self.conn.lock().await;
                let conn = conn.deref_mut();
                let mut query = _repo_::query();
                let mut fltr = if let Some(filter) = self.selector_filter {
                    _filter_@{ selector }@(&filter)?
                } else {
                    filter!()
                };
                @%- if def.use_cache() %@
                let extra_filter = self.extra_filter.clone().unwrap_or_default();
                @%- endif %@
                if let Some(filter) = self.extra_filter {
                    fltr = fltr.and(filter);
                }
                @%- if def.has_free_order() %@
                anyhow::ensure!(self.order_by_fields.is_empty() || self.cursor.is_none(), "order_by cannot be used with a cursor.");
                anyhow::ensure!(self.order_by_fields.is_empty() || !self.reverse, "order_by cannot be used with reverse.");
                @%- endif %@
                if let Some(cursor) = self.cursor {
                    fltr = _cursor(fltr, &cursor)?;
                }
                query = query.filter(fltr);
                query = query.join(self.joiner);
                query = query.with_filter_flag(self.filter_flag);
                @%- if def.has_free_order() %@
                if !self.order_by_fields.is_empty() {
                    query = query.order_by(_order_by_fields(&self.order_by_fields));
                } else {
                match self.order.unwrap_or_default() {
                    @%- for (order, fields) in selector_def.orders %@
                    _@{ mod_name }@::@{ pascal_name }@Query@{ selector|pascal }@Order::@{ order|pascal }@ => {
                        if !self.reverse {
                            query = query.@{ selector_def.db_order(order, false) }@;
                        } else {
                            query = query.@{ selector_def.db_order(order, true) }@;
                        }
                    }
                    @%- endfor %@
                    _@{ mod_name }@::@{ pascal_name }@Query@{ selector|pascal }@Order::_None => {}
                }
                }
                @%- else %@
                match self.order.unwrap_or_default() {
                    @%- for (order, fields) in selector_def.orders %@
                    _@{ mod_name }@::@{ pascal_name }@Query@{ selector|pascal }@Order::@{ order|pascal }@ => {
                        if !self.reverse {
                            query = query.@{ selector_def.db_order(order, false) }@;
                        } else {
                            query = query.@{ selector_def.db_order(order, true) }@;
                        }
                    }
                    @%- endfor %@
                    _@{ mod_name }@::@{ pascal_name }@Query@{ selector|pascal }@Order::_None => {}
                }
                @%- endif %@
                query = query.when(self.limit > 0, |v| v.limit(self.limit));
                query = query.when(self.offset > 0, |v| v.offset(self.offset));
                @%- if def.is_soft_delete() %@
                query = query.when(self.with_trashed, |v| v.with_trashed());
                @%- endif %@
                @%- if def.use_cache() %@
                use domain::models::Check_ as _;
                let mut excluded = 0;
                let result = query
                    .select_from_cache(conn)
                    .await?
                    .into_iter()
                    .filter_map(|v| {
                        let v = Box::new(v) as Box<dyn @{ pascal_name }@>;
                        if extra_filter.check(&*v).unwrap_or(true) {
                            Some(v)
                        } else {
                            excluded += 1;
                            None
                        }
                    })
                    .collect();
                if excluded > 0 {
                    // This is usually not an issue, but if it occurs frequently, please review the process.
                    log::warn!(target: "db_@{ db|snake }@::@{ group_name|snake }@::@{ mod_name }@", ctx = conn.ctx_no(); "Objects updated while querying have been excluded: count={}.", excluded);
                }
                Ok(result)
                @%- else %@
                Ok(query.select(conn).await?.into_iter().map(|v| Box::new(v) as Box<dyn @{ pascal_name }@>).collect())
                @%- endif %@
            }
            /// Retrieve via stream
            /// Streams do not support filter_flag.
            async fn stream(self: Box<Self>, single_transaction: bool) -> anyhow::Result<std::pin::Pin<Box<dyn futures::Stream<Item=anyhow::Result<Box<dyn @{ pascal_name }@>>> + Send>>> {
                let mut conn = self.conn.clone().lock_owned().await;
                let conn = conn.deref_mut();
                conn.begin_read_tx().await?;
                let mut query = _repo_::query();
                let mut fltr = if let Some(filter) = self.selector_filter {
                    _filter_@{ selector }@(&filter)?
                } else {
                    filter!()
                };
                let extra_filter = self.extra_filter.clone().unwrap_or_default();
                if let Some(filter) = self.extra_filter {
                    fltr = fltr.and(filter);
                }
                @%- if def.has_free_order() %@
                anyhow::ensure!(self.order_by_fields.is_empty() || self.cursor.is_none(), "order_by cannot be used with a cursor.");
                anyhow::ensure!(self.order_by_fields.is_empty() || !self.reverse, "order_by cannot be used with reverse.");
                @%- endif %@
                if let Some(cursor) = self.cursor {
                    fltr = _cursor(fltr, &cursor)?;
                }
                query = query.filter(fltr.clone());
                let joiner = self.joiner;
                @%- if def.has_free_order() %@
                if !self.order_by_fields.is_empty() {
                    query = query.order_by(_order_by_fields(&self.order_by_fields));
                } else {
                match self.order.unwrap_or_default() {
                    @%- for (order, fields) in selector_def.orders %@
                    _@{ mod_name }@::@{ pascal_name }@Query@{ selector|pascal }@Order::@{ order|pascal }@ => {
                        if !self.reverse {
                            query = query.@{ selector_def.db_order(order, false) }@;
                        } else {
                            query = query.@{ selector_def.db_order(order, true) }@;
                        }
                    }
                    @%- endfor %@
                    _@{ mod_name }@::@{ pascal_name }@Query@{ selector|pascal }@Order::_None => {}
                }
                }
                @%- else %@
                match self.order.unwrap_or_default() {
                    @%- for (order, fields) in selector_def.orders %@
                    _@{ mod_name }@::@{ pascal_name }@Query@{ selector|pascal }@Order::@{ order|pascal }@ => {
                        if !self.reverse {
                            query = query.@{ selector_def.db_order(order, false) }@;
                        } else {
                            query = query.@{ selector_def.db_order(order, true) }@;
                        }
                    }
                    @%- endfor %@
                    _@{ mod_name }@::@{ pascal_name }@Query@{ selector|pascal }@Order::_None => {}
                }
                @%- endif %@
                query = query.when(self.limit > 0, |v| v.limit(self.limit));
                query = query.when(self.offset > 0, |v| v.offset(self.offset));
                @%- if def.is_soft_delete() %@
                query = query.when(self.with_trashed, |v| v.with_trashed());
                @%- endif %@
                use db::models::@{ group_name|snake|ident }@::@{ mod_name|ident }@::InnerPrimary as _InnerPrimary_;
                let list: Vec<_InnerPrimary_> = query.select_for(conn).await?;
                if !single_transaction {
                    conn.release_read_tx()?;
                }

                let conn = self.conn;
                use domain::models::Check_ as _;
                use futures::StreamExt as _;
                Ok(async_stream::stream! {
                    let chunks = list.chunks(db::STREAM_CHUNK_SIZE);
                    let mut ret = None;
                    let mut excluded = 0;
                    for chunk in chunks {
                        let pks: Vec<_InnerPrimary_> = chunk.to_vec();
                        let joiner = joiner.clone();
                        let mut conn_lock = conn.clone().lock_owned().await;
                        let handle = tokio::spawn(async move {
                            async fn func(conn: &mut db::DbConn, pks: &Vec<_InnerPrimary_>, joiner: Option<Box<Joiner_>>) -> anyhow::Result<Vec<_@{ pascal_name }@@% if def.use_cache() %@Cache@% endif %@>> {
                                conn.begin_read_tx().await?;
                                let list = _repo_::find_many@% if def.use_cache() %@_from_cache@% endif %@@% if def.is_soft_delete() %@_with_trashed@% endif %@(conn, pks, joiner@% if !def.use_cache() %@, None, None@% endif %@).await?;
                                conn.release_read_tx()?;
                                let mut map: ahash::HashMap<_InnerPrimary_, _>  = list.into_iter().map(|v| ((&v).into(), v)).collect();
                                let mut ret = vec![];
                                for pk in pks {
                                    if let Some(v) = map.remove(pk) {
                                        ret.push(v);
                                    }
                                }
                                Ok(ret)
                            }
                            let conn = conn_lock.deref_mut();
                            match func(conn, &pks, joiner.clone()).await {
                                Ok(r) => Ok(r),
                                Err(e) => {
                                    if db::DbConn::is_retryable_error(&e) {
                                        conn.reset_tx();
                                        func(conn, &pks, joiner).await
                                    } else {
                                        Err(e)
                                    }
                                }
                            }
                        });
                        if let Some(list) = ret.take() {
                            for v in list {
                                let v = Box::new(v) as Box<dyn @{ pascal_name }@>;
                                if extra_filter.check(&*v).unwrap_or(true) {
                                    yield Ok(v);
                                } else {
                                    excluded += 1;
                                }
                            }
                        }
                        ret = Some(handle.await??);
                    }
                    if let Some(list) = ret.take() {
                        for v in list {
                            let v = Box::new(v) as Box<dyn @{ pascal_name }@>;
                            if extra_filter.check(&*v).unwrap_or(true) {
                                yield Ok(v);
                            } else {
                                excluded += 1;
                            }
                        }
                    }
                    let mut conn_lock = conn.clone().lock_owned().await;
                    let conn = conn_lock.deref_mut();
                    if excluded > 0 {
                        // This is usually not an issue, but if it occurs frequently, please review the process.
                        log::warn!(target: "db_@{ db|snake }@::@{ group_name|snake }@::@{ mod_name }@", ctx = conn.ctx_no(); "Objects updated while streaming have been excluded: count={}.", excluded);
                    }
                    if single_transaction {
                        conn.release_read_tx()?;
                    }
                }.boxed())
            }
            async fn count(self: Box<Self>) -> anyhow::Result<i64> {
                let mut conn = self.conn.lock().await;
                let conn = conn.deref_mut();
                let mut query = _repo_::query();
                let mut fltr = if let Some(filter) = self.selector_filter {
                    _filter_@{ selector }@(&filter)?
                } else {
                    filter!()
                };
                if let Some(filter) = self.extra_filter {
                    fltr = fltr.and(filter);
                }
                if let Some(cursor) = self.cursor {
                    fltr = _cursor(fltr, &cursor)?;
                }
                query = query.filter(fltr);
                @%- if def.is_soft_delete() %@
                query = query.when(self.with_trashed, |v| v.with_trashed());
                @%- endif %@
                Ok(query.count(conn).await?)
            }
            fn selector_filter(mut self: Box<Self>, filter: _@{ mod_name }@::@{ pascal_name }@Query@{ selector|pascal }@Filter) -> Box<dyn _Query@{ selector|pascal }@Builder> { self.selector_filter = Some(filter); self }
            fn extra_filter(mut self: Box<Self>, filter: Filter_) -> Box<dyn _Query@{ selector|pascal }@Builder> { self.extra_filter = Some(filter); self }
            fn with_filter_flag(mut self: Box<Self>, name: &'static str, filter: Filter_) -> Box<dyn _Query@{ selector|pascal }@Builder> { self.filter_flag.insert(name, filter); self }
            fn with_filter_flag_when(self: Box<Self>, condition: bool, name: &'static str, filter: Filter_) -> Box<dyn _Query@{ selector|pascal }@Builder> {
                if condition {
                    self.with_filter_flag(name, filter)
                } else {
                    self
                }
            }
            fn cursor(mut self: Box<Self>, cursor: _@{ mod_name }@::@{ pascal_name }@Query@{ selector|pascal }@Cursor) -> Box<dyn _Query@{ selector|pascal }@Builder> { self.cursor = Some(cursor); self }
            fn order_by(mut self: Box<Self>, order: _@{ mod_name }@::@{ pascal_name }@Query@{ selector|pascal }@Order) -> Box<dyn _Query@{ selector|pascal }@Builder> { self.order = Some(order); self  }
            @%- if def.has_free_order() %@
            fn order_by_fields(mut self: Box<Self>, order: Vec<_@{ mod_name }@::@{ pascal_name }@OrderBy>) -> Box<dyn _Query@{ selector|pascal }@Builder> { self.order_by_fields = order; self  }
            @%- endif %@
            fn reverse(mut self: Box<Self>, mode: bool) -> Box<dyn _Query@{ selector|pascal }@Builder> { self.reverse = mode; self  }
            fn limit(mut self: Box<Self>, limit: usize) -> Box<dyn _Query@{ selector|pascal }@Builder> { self.limit = limit; self  }
            fn offset(mut self: Box<Self>, offset: usize) -> Box<dyn _Query@{ selector|pascal }@Builder> { self.offset = offset; self  }
            @%- if def.is_soft_delete() %@
            fn with_trashed(mut self: Box<Self>, mode: bool) -> Box<dyn _Query@{ selector|pascal }@Builder> { self.with_trashed = mode; self  }
            @%- endif %@
            fn join(mut self: Box<Self>, joiner: Option<Box<Joiner_>>) -> Box<dyn _Query@{ selector|pascal }@Builder>  {
                self.joiner = Joiner_::merge(self.joiner, joiner);
                self
            }
        }
        Box::new(V {
            conn: self._conn.clone(),
            selector_filter: None,
            extra_filter: None,
            filter_flag: Default::default(),
            cursor: None,
            order: None,
            @%- if def.has_free_order() %@
            order_by_fields: Vec::new(),
            @%- endif %@
            reverse: false,
            limit: 0,
            offset: 0,
            @%- if def.is_soft_delete() %@
            with_trashed: false,
            @%- endif %@
            joiner: None,
        })
    }
    @%- endfor %@
    @%- if def.use_cache() %@
    fn find(&self, id: @{ def.primaries()|fmt_join_with_paren("{domain_outer_owned}", ", ") }@) -> Box<dyn _@{ pascal_name }@QueryFindBuilder> {
        struct V {
            conn: std::sync::Arc<tokio::sync::Mutex<db::DbConn>>,
            id: @{ def.primaries()|fmt_join_with_paren("{domain_outer_owned}", ", ") }@,
            filter: Option<Filter_>,
            filter_flag: std::collections::BTreeMap<&'static str, Filter_>,
            @%- if def.is_soft_delete() %@
            with_trashed: bool,
            @%- endif %@
            joiner: Option<Box<Joiner_>>,
        }
        #[allow(unused_imports)]
        use _@{ pascal_name }@QueryFindBuilder as _QueryFindBuilder;
        #[async_trait]
        impl _@{ pascal_name }@QueryFindBuilder for V {
            async fn query(self: Box<Self>) -> anyhow::Result<Option<Box<dyn @{ pascal_name }@>>> {
                let mut conn = self.conn.lock().await;
                let conn = conn.deref_mut();
                let mut joiner = if let Some(filter) = &self.filter {
                    Joiner_::merge(self.joiner, filter.joiner_cache_only())
                } else {
                    self.joiner
                };
                for filter in self.filter_flag.values() {
                    joiner = Joiner_::merge(joiner, filter.joiner_cache_only())
                }
                @%- if def.is_soft_delete() %@
                let obj = if self.with_trashed {
                    _repo_::find_optional_from_cache_with_trashed(conn, @{ def.primaries()|fmt_join_with_paren2("self.id{convert_from_entity}.clone()", "self.id.{index}.clone(){convert_from_entity}", ", ") }@, joiner).await?
                } else {
                    _repo_::find_optional_from_cache(conn, @{ def.primaries()|fmt_join_with_paren2("self.id{convert_from_entity}.clone()", "self.id.{index}.clone(){convert_from_entity}", ", ") }@, joiner).await?
                };
                @%- else %@
                let obj = _repo_::find_optional_from_cache(conn, @{ def.primaries()|fmt_join_with_paren2("self.id{convert_from_entity}.clone()", "self.id.{index}.clone(){convert_from_entity}", ", ") }@, joiner).await?;
                @%- endif %@
                if let Some(mut obj) = obj {
                    let mut check = Ok(true);
                    use domain::models::Check_ as _;
                    if let Some(filter) = &self.filter {
                        check = filter.check(&obj as &dyn @{ pascal_name }@);
                    }
                    for (name, filter) in &self.filter_flag {
                        if let Ok(r) = filter.check(&obj as &dyn @{ pascal_name }@) {
                            obj._filter_flag.insert(name, r);
                        } else {
                            check = Err(anyhow::anyhow!(""));
                        }
                    }
                    match check {
                        Ok(true) => Ok(Some(Box::new(obj) as Box<dyn @{ pascal_name }@>)),
                        Ok(false) => {
                            log::warn!(target: "db_@{ db|snake }@::@{ group_name|snake }@::@{ mod_name }@", ctx = conn.ctx_no(); "Forbidden: {:?}", @{ def.primaries()|fmt_join_with_paren2("self.id.clone()", "self.id.{index}.clone()", ", ") }@);
                            Ok(None)
                        }
                        Err(_) => {
                            @%- if def.is_soft_delete() %@
                            let flags = if self.with_trashed {
                                _repo_::exists_with_trashed(conn, @{ def.primaries()|fmt_join_with_paren2("self.id{convert_from_entity}.clone()", "self.id.{index}.clone(){convert_from_entity}", ", ") }@, self.filter, Some(self.filter_flag)).await?
                            } else {
                                _repo_::exists(conn, @{ def.primaries()|fmt_join_with_paren2("self.id{convert_from_entity}.clone()", "self.id.{index}.clone(){convert_from_entity}", ", ") }@, self.filter, Some(self.filter_flag)).await?
                            };
                            @%- else %@
                            let flags = _repo_::exists(conn, @{ def.primaries()|fmt_join_with_paren2("self.id{convert_from_entity}.clone()", "self.id.{index}.clone(){convert_from_entity}", ", ") }@, self.filter, Some(self.filter_flag)).await?;
                            @%- endif %@
                            if let Some(mut flags) = flags {
                                obj._filter_flag.append(&mut flags);
                                Ok(Some(Box::new(obj) as Box<dyn @{ pascal_name }@>))
                            } else {
                                log::warn!(target: "db_@{ db|snake }@::@{ group_name|snake }@::@{ mod_name }@", ctx = conn.ctx_no(); "Forbidden: {:?}", @{ def.primaries()|fmt_join_with_paren2("self.id", "self.id.{index}", ", ") }@);
                                Ok(None)
                            }
                        }
                    }
                } else {
                    Ok(None)
                }
            }
            fn filter(mut self: Box<Self>, filter: Filter_) -> Box<dyn _QueryFindBuilder> {
                self.filter = Some(filter);
                self
            }
            fn with_filter_flag(mut self: Box<Self>, name: &'static str, filter: Filter_) -> Box<dyn _QueryFindBuilder> {
                self.filter_flag.insert(name, filter);
                self
            }
            fn with_filter_flag_when(self: Box<Self>, condition: bool, name: &'static str, filter: Filter_) -> Box<dyn _QueryFindBuilder> {
                if condition {
                    self.with_filter_flag(name, filter)
                } else {
                    self
                }
            }
            @%- if def.is_soft_delete() %@
            fn with_trashed(mut self: Box<Self>, mode: bool) -> Box<dyn _QueryFindBuilder> {
                self.with_trashed = mode;
                self
            }
            @%- endif %@
            fn join(mut self: Box<Self>, joiner: Option<Box<Joiner_>>) -> Box<dyn _QueryFindBuilder> {
                self.joiner = Joiner_::merge(self.joiner, joiner);
                self
            }
        }
        Box::new(V {
            conn: self._conn.clone(),
            id,
            filter: None,
            filter_flag: Default::default(),
            @%- if def.is_soft_delete() %@
            with_trashed: false,
            @%- endif %@
            joiner: None,
        })
    }
    @%- else %@
    fn find(&self, id: @{ def.primaries()|fmt_join_with_paren("{domain_outer_owned}", ", ") }@) -> Box<dyn _@{ pascal_name }@QueryFindBuilder> {
        struct V {
            conn: std::sync::Arc<tokio::sync::Mutex<db::DbConn>>,
            id: @{ def.primaries()|fmt_join_with_paren("{domain_outer_owned}", ", ") }@,
            filter: Option<Filter_>,
            filter_flag: std::collections::BTreeMap<&'static str, Filter_>,
            @%- if def.is_soft_delete() %@
            with_trashed: bool,
            @%- endif %@
            joiner: Option<Box<Joiner_>>,
        }
        #[allow(unused_imports)]
        use _@{ pascal_name }@QueryFindBuilder as _QueryFindBuilder;
        #[async_trait]
        impl _@{ pascal_name }@QueryFindBuilder for V {
            async fn query(self: Box<Self>) -> anyhow::Result<Option<Box<dyn @{ pascal_name }@>>> {
                let mut conn = self.conn.lock().await;
                let conn = conn.deref_mut();
                @%- if def.is_soft_delete() %@
                let obj = if self.with_trashed {
                    _repo_::find_optional_with_trashed(conn, @{ def.primaries()|fmt_join_with_paren2("self.id{convert_from_entity}", "self.id.{index}{convert_from_entity}", ", ") }@, self.joiner, self.filter, Some(self.filter_flag)).await?
                } else {
                    _repo_::find_optional(conn, @{ def.primaries()|fmt_join_with_paren2("self.id{convert_from_entity}", "self.id.{index}{convert_from_entity}", ", ") }@, self.joiner, self.filter, Some(self.filter_flag)).await?
                };
                @%- else %@
                let obj = _repo_::find_optional(conn, @{ def.primaries()|fmt_join_with_paren2("self.id{convert_from_entity}", "self.id.{index}{convert_from_entity}", ", ") }@, self.joiner, self.filter, Some(self.filter_flag)).await?;
                @%- endif %@
                if let Some(obj) = obj {
                    Ok(Some(Box::new(obj) as Box<dyn @{ pascal_name }@>))
                } else {
                    Ok(None)
                }
            }
            fn filter(mut self: Box<Self>, filter: Filter_) -> Box<dyn _QueryFindBuilder> {
                self.filter = Some(filter);
                self
            }
            fn with_filter_flag(mut self: Box<Self>, name: &'static str, filter: Filter_) -> Box<dyn _QueryFindBuilder> {
                self.filter_flag.insert(name, filter);
                self
            }
            fn with_filter_flag_when(self: Box<Self>, condition: bool, name: &'static str, filter: Filter_) -> Box<dyn _QueryFindBuilder> {
                if condition {
                    self.with_filter_flag(name, filter)
                } else {
                    self
                }
            }
            @%- if def.is_soft_delete() %@
            fn with_trashed(mut self: Box<Self>, mode: bool) -> Box<dyn _QueryFindBuilder> {
                self.with_trashed = mode;
                self
            }
            @%- endif %@
            fn join(mut self: Box<Self>, joiner: Option<Box<Joiner_>>) -> Box<dyn _QueryFindBuilder> {
                self.joiner = Joiner_::merge(self.joiner, joiner);
                self
            }
        }
        Box::new(V {
            conn: self._conn.clone(),
            id,
            filter: None,
            filter_flag: Default::default(),
            @%- if def.is_soft_delete() %@
            with_trashed: false,
            @%- endif %@
            joiner: None,
        })
    }
    @%- endif %@
}
@{-"\n"}@