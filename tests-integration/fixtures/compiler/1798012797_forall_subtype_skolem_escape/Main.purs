module Main where

consume :: forall b. ((b -> b) -> Int) -> b
consume f = consume f

polymorphic :: (forall a. a -> a) -> Int
polymorphic f = f 0

leak = consume polymorphic
