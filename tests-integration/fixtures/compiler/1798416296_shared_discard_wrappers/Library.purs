-- @inline export twice arity=3
module Library where

import Prelude

ignore :: forall f a. Functor f => f a -> f Unit
ignore action = void action

step :: forall m a b. Bind m => m a -> (a -> m b) -> m b
step action next = action >>= next

twice :: forall m a. Bind m => m a -> (a -> m a) -> m a
twice action next = (action >>= next) >>= next
