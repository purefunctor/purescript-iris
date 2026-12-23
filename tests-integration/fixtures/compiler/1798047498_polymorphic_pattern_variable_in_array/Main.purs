module Main where

data Box a = Box a

useIdentities :: Array (forall a. a -> a) -> Int
useIdentities _ = 0

useMonomorphic :: Array (Int -> Int) -> Int
useMonomorphic _ = 0

applyFlipped :: forall a b. a -> (a -> b) -> b
applyFlipped a f = f a

infixl 1 applyFlipped as #

single :: Box (forall a. a -> a) -> Int
single (Box f) = [ f ] # useIdentities

several :: Box (forall a. a -> a) -> Int
several (Box f) = [ f, f ] # useIdentities

recordPun :: { f :: forall a. a -> a } -> Int
recordPun { f } = [ f ] # useIdentities

checked :: Box (forall a. a -> a) -> Int
checked (Box f) = useMonomorphic [ f ]
