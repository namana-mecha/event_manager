use std::{
    any::{Any, TypeId},
    cell::RefCell,
    collections::HashMap,
    rc::Rc,
};

pub struct EventManager {
    registry: HashMap<TypeId, Box<dyn Any>>,
}

impl EventManager {
    pub fn new() -> Self {
        Self {
            registry: Default::default(),
        }
    }

    pub fn register_event<E: Event>(&mut self) {
        if self.registry.contains_key(&TypeId::of::<E>()) {
            panic!("Event was already registered!")
        }
        self.registry
            .insert(TypeId::of::<E>(), Box::new(EventHandlers::<E>::new()));
    }

    pub fn register_component<C: Component>(&mut self, component: C) -> RegisteredComponent<C> {
        RegisteredComponent::new(component)
    }

    pub fn subscribe_event<E: Event, C: EventHandler<E> + Component>(
        &mut self,
        component: RegisteredComponent<C>,
    ) {
        self.get_event_handlers::<E>().insert_handler(component);
    }

    pub fn send_event<E: Event>(&mut self, event: E) {
        self.get_event_handlers::<E>().send_event(event);
    }

    fn get_event_handlers<E: Event>(&mut self) -> &mut EventHandlers<E> {
        self.registry
            .get_mut(&TypeId::of::<E>())
            .expect("Event was not registered!")
            .downcast_mut::<EventHandlers<E>>()
            .unwrap()
    }
}

pub trait Event: 'static {}

pub trait EventHandler<E: Event>: 'static {
    fn handle(&mut self, event: E) -> E;
}

struct EventHandlers<E: Event> {
    handlers: Vec<Box<dyn EventHandler<E>>>,
}

impl<E: Event> EventHandlers<E> {
    fn new() -> Self {
        Self { handlers: vec![] }
    }

    fn send_event(&mut self, mut event: E) {
        for handler in &mut self.handlers {
            event = handler.handle(event);
        }
    }

    fn insert_handler(&mut self, handler: impl EventHandler<E> + 'static) {
        self.handlers.push(Box::new(handler));
    }
}

pub struct RegisteredComponent<T: Component>(Rc<RefCell<T>>);

impl<T: Component> RegisteredComponent<T> {
    fn new(component: T) -> Self {
        Self(Rc::new(RefCell::new(component)))
    }
}

impl<E: Event, T: Component + EventHandler<E>> EventHandler<E> for RegisteredComponent<T> {
    fn handle(&mut self, event: E) -> E {
        self.0.borrow_mut().handle(event)
    }
}

pub trait Component {
    fn build(&mut self, app: &mut EventManager);
}
