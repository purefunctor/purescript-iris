module Main where

import Prelude

data Box a = Box a

identities :: { run :: forall a. a -> a }
identities = { run: \value -> value }

boxed :: Box { run :: forall a. a -> a }
boxed = Box identities

unbox :: forall a. Box a -> a
unbox (Box value) = value

zeta = let one = 1 in (unbox (alpha one)).run (alphaCount 1)

alpha count = if count == 0 then boxed else const boxed (\_ -> zeta)

alphaCount count = if count == 0 then zeta else count
