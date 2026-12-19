use laravel::event::Event;

#[derive(Event)]
pub struct ExampleEvent {
    pub id: u64,
}

/// Something changed in a bar's service: an order, a round, a dish ready or a table paid. It
/// carries only the site, so every screen of the site refreshes what its own user may see.
#[derive(Event)]
#[event(broadcast(private = "establishments.{establishment_id}.service"))]
pub struct ServiceUpdated {
    pub establishment_id: i64,
}
