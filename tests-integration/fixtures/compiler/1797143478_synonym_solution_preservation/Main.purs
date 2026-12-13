module Main where

type Ignore a = String
type Via a = Array (Ignore a)
type Identity :: forall k. k -> k
type Identity a = a
type Both a = a -> Ignore a

combine :: forall a. a -> { erased :: Via a, kept :: Identity Int, both :: Both Int } -> a
combine x _ = x

result x = combine x x
