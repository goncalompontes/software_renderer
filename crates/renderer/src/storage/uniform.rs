use std::any::type_name;
use std::ops::{Deref, DerefMut};
use std::sync::{RwLock, RwLockReadGuard, RwLockWriteGuard};

pub trait Uniform: 'static {}

pub enum UniformEntry<T> {
    Immutable(T),
    Mutable(RwLock<T>),
}

pub enum Ref<'a, T: ?Sized> {
    Borrow(&'a T),
    Guard(RwLockReadGuard<'a, T>),
}

pub enum Mut<'a, T: ?Sized> {
    Guard(RwLockWriteGuard<'a, T>),
}

impl<'a, T> From<&'a T> for Ref<'a, T> {
    fn from(borrow: &'a T) -> Self {
        Ref::Borrow(borrow)
    }
}

impl<'a, T> From<RwLockReadGuard<'a, T>> for Ref<'a, T> {
    fn from(guard: RwLockReadGuard<'a, T>) -> Self {
        Ref::Guard(guard)
    }
}

impl<'a, T: ?Sized> Deref for Ref<'a, T> {
    type Target = T;
    fn deref(&self) -> &Self::Target {
        match self {
            Ref::Borrow(r) => r,
            Ref::Guard(g) => g,
        }
    }
}

impl<'a, T> From<RwLockWriteGuard<'a, T>> for Mut<'a, T> {
    fn from(guard: RwLockWriteGuard<'a, T>) -> Self {
        Mut::Guard(guard)
    }
}

impl<'a, T: ?Sized> Deref for Mut<'a, T> {
    type Target = T;
    fn deref(&self) -> &Self::Target {
        match self {
            Mut::Guard(g) => g,
        }
    }
}

impl<'a, T: ?Sized> DerefMut for Mut<'a, T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        match self {
            Mut::Guard(g) => g,
        }
    }
}

impl<T> UniformEntry<T> {
    pub fn immutable(value: T) -> Self {
        UniformEntry::Immutable(value)
    }

    pub fn mutable(value: T) -> Self {
        UniformEntry::Mutable(RwLock::new(value))
    }

    pub fn as_ref(&self) -> Ref<T> {
        match self {
            UniformEntry::Immutable(r) => Ref::Borrow(r),
            UniformEntry::Mutable(g) => Ref::Guard(g.read().unwrap()),
        }
    }

    pub fn as_mut(&self) -> Mut<T> {
        match self {
            UniformEntry::Immutable(_) => {
                panic!(
                    "Cannot get a mutable reference to {} as it was not declared as a mutable uniform.",
                    type_name::<T>()
                )
            }
            UniformEntry::Mutable(m) => Mut::Guard(m.write().unwrap()),
        }
    }

    pub fn into_inner(self) -> T {
        match self {
            UniformEntry::Immutable(r) => r,
            UniformEntry::Mutable(m) => m.into_inner().unwrap(),
        }
    }
}

