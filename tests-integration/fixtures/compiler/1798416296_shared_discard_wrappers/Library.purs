module Library where

import Prelude

ignore :: forall f a. Functor f => f a -> f Unit
ignore action = void action

step :: forall m a b. Bind m => m a -> (a -> m b) -> m b
step action next = action >>= next
