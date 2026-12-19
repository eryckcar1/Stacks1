use mod_api::{self, DataLoadContext, Hooks, ModifyDefaultComponentsEvent};

const LIMIT: i64 = 1000;

#[derive(Default)]
struct Mod;

#[mod_api::horizon_mod]
impl Hooks for Mod {
    fn modify_default_components(
        &self,
        _context: &dyn DataLoadContext,
        event: &mut ModifyDefaultComponentsEvent<'_>,
    ) {
        if let Some(size) = event.components.get_mut("minecraft:max_stack_size") {
            if size.as_i64().map_or(false, |n| n > 1) {
                *size = LIMIT.into();
            }
        }
    }
}
