module Main where

data Box a = Box a

identities :: { run :: forall a. a -> a }
identities = { run: \value -> value }

boxed :: Box { run :: forall a. a -> a }
boxed = Box identities

make n = boxed
  where
  ignored = call n

call n = case make n of
  Box record -> record.run 1
