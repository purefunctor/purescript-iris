module Main where

data Box a = Box a

identities :: { run :: forall a. a -> a }
identities = { run: \value -> value }

boxed :: Box { run :: forall a. a -> a }
boxed = Box identities

unbox :: forall a. Box a -> a
unbox (Box value) = value

keep :: forall a b. a -> b -> a
keep value _ = value

zeta n = (unbox (alpha n)).run n

alpha n = keep boxed (\_ -> zeta)

outer = 1
  where
  zeta n = (unbox (alpha n)).run n

  alpha n = keep boxed (\_ -> zeta)
