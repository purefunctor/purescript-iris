module Main where

import Prelude

data Box a = Box a

identities :: { run :: forall a. a -> a }
identities = { run: \value -> value }

boxed :: Box { run :: forall a. a -> a }
boxed = Box identities

unbox :: forall a. Box a -> a
unbox (Box value) = value

outer :: Int -> Int
outer count = zeta
  where
  zeta = let one = 1 in (unbox (alpha one)).run count

  alpha number = if number == 0 then boxed else const boxed (\_ -> zeta)
