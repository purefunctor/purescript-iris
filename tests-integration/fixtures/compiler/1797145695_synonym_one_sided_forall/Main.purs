module Main where

type Identity a = a
data Box a = Box a

unbox :: forall r. Box (forall (s :: Type). r) -> r
unbox (Box x) = x

boxed :: Box (Identity Int)
boxed = Box 0

result = unbox boxed

box :: forall r. r -> Box (forall (s :: Type). r)
box x = Box x

consume :: Box (Identity Int) -> Int
consume (Box x) = x

argument x = consume (box x)
