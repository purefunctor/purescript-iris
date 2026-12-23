module Main where

import Prelude

data Box a = Box a

identities :: { run :: forall a. a -> a }
identities = { run: \value -> value }

boxed :: Box { run :: forall a. a -> a }
boxed = Box identities

unbox :: forall a. Box a -> a
unbox (Box value) = value

keep :: forall a b. a -> b -> a
keep value _ = value

offset = 1

zeta = const (\n -> (unbox (alpha n)).run n) (case offset of alpha -> alpha)

alpha count = if count == 0 then boxed else const boxed (\_ -> zeta count)
