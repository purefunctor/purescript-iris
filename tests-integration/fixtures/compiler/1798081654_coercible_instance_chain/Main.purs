module Main where

import Prim.Coerce (class Coercible)
import Safe.Coerce (coerce)

data Box a = Box a

type role Box nominal

instance first :: Coercible (Box Int) (Box String)
else instance second :: Coercible (Box Int) (Box Boolean)

toString :: Box Int -> Box String
toString = coerce

toBoolean :: Box Int -> Box Boolean
toBoolean = coerce
