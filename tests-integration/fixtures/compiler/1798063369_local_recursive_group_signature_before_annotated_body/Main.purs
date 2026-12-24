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

outer :: Int -> Boolean
outer count = start count
  where
  start :: Int -> Boolean
  start _ = (unbox alpha).run true

  alpha = (keep boxed (\_ -> start 0)) :: Box { run :: forall a. a -> a }
