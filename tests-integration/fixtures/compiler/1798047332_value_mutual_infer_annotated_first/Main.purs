module Main where

data Box a = Box a

identities :: { run :: forall a. a -> a }
identities = { run: \value -> value }

boxed :: Box { run :: forall a. a -> a }
boxed = Box identities

unbox :: forall a. Box a -> a
unbox (Box value) = value

start :: Int -> Boolean
start _ = link boxed

link box = if start 0 then true else use box

use box = if link box then (unbox box).run true else (unbox box).run false
