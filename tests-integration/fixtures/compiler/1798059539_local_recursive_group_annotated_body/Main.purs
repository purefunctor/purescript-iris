module Main where

import Prelude

data Box a = Box a

identities :: { run :: forall a. a -> a }
identities = { run: \value -> value }

boxed :: Box { run :: forall a. a -> a }
boxed = Box identities

unbox :: forall a. Box a -> a
unbox (Box value) = value

outer :: Int -> Boolean
outer count = alpha count
  where
  use box = if link box then (unbox box).run true else (unbox box).run false

  link box = if alpha 0 then true else use box

  alpha = (\_ -> link boxed) :: Int -> Boolean
