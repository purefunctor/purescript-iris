module Main where

data Box a = Box a

identities :: { run :: forall a. a -> a }
identities = { run: \value -> value }

boxed :: Box { run :: forall a. a -> a }
boxed = Box identities

unbox :: forall a. Box a -> a
unbox (Box value) = value

zeta = (\_ -> (unbox (alpha 1)).run 1) :: Int -> Int

alpha = (\_ -> let use = zeta in boxed) :: Int -> Box { run :: forall a. a -> a }
