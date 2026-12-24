module Hidden (Hidden, run) where

import Prim.Coerce (class Coercible)

newtype Hidden (row :: Row Type) = Hidden Int

type role Hidden nominal

run :: forall a b. a -> (Coercible (Hidden (x :: a)) (Hidden (x :: b)) => a -> b) -> b
run a k = k a
