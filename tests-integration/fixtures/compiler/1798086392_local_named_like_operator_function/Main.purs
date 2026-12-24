module Main where

infixl 6 plus as +
data Box a = Box a
plus :: Int -> Int -> Int
plus a _ = a
boxed :: Box { run :: forall a. a -> a }
boxed = Box identities
identities :: { run :: forall a. a -> a }
identities = { run: \value -> value }
unbox :: forall a. Box a -> a
unbox (Box value) = value
test = \pass ->
  let
    plus = pass (pass boxed)
    zed = (unbox (pass boxed)).run (1 + 1)
  in
    plus
