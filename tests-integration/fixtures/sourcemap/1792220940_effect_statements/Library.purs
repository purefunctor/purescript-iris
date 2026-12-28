module Library where

import Prelude

ignore :: forall f a. Functor f => f a -> f Unit
ignore action = void action

ignoreResult :: forall f a. Functor f => f a -> f Unit
ignoreResult = void

step :: forall m a b. Bind m => m a -> (a -> m b) -> m b
step action next = action >>= next
