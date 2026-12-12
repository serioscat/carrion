- default egui widgets
- tooltip by method (`resp.on_hover_text(...)`, `resp.on_hover_ui(|ui| { ... })`)
- tooltip by struct `Tooltip::widget(&resp).show(|ui| { ... })`
- ```rust
let hook_manager = HookManager::new();
// args: RHashMap<RString, Value>
hook_manager.declare("hookable_fn", |args| println!("unhooked fn"));
let hook = hook_manager.get("plugin_id", "hookable_fn");
// plugin_id, hook_id, priority, hook_fn
let hook_id = hook_manager.hook("plugin_id", "hookalbe_fn", 10, |args| println!("hooked fn"))
hook_manager.unhook(hook_id);
hook_manager.unhook_all();
```