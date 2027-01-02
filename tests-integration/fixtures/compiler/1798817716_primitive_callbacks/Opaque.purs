module Opaque where

foreign import call :: forall a b. (a -> a -> b) -> a -> a -> b
