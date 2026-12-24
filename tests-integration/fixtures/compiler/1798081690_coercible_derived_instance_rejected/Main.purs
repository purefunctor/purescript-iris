module Main where

import Prim.Coerce (class Coercible)
import Safe.Coerce (coerce)

data Box a = Box a

type role Box nominal

newtype Age = Age Int

derive instance Coercible (Box Int) (Box String)

derive newtype instance Coercible (Box Int) (Box Age)

toString :: Box Int -> Box String
toString = coerce

toAge :: Box Int -> Box Age
toAge = coerce
