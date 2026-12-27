module Library where

import Prelude

ignore :: forall f a. Functor f => f a -> f Unit
ignore action = void action
