module Main where

import Prim.Coerce (class Coercible)
import Safe.Coerce (coerce)

data Box a = Box a

type role Box nominal

instance Coercible (Box Int) (Box String)

unbox :: forall a. Box a -> a
unbox (Box a) = a

wrong :: String
wrong = unbox (coerce (Box 1))
