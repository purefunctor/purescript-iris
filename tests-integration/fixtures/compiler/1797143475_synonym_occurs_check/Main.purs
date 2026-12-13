module Main where

type Ignore a = String

type Apply f a = f a

type Identity :: forall k. k -> k
type Identity a = a

direct :: forall a. a -> Array (Ignore a) -> a
direct x _ = x

applied :: forall a. a -> Array (Apply Ignore a) -> a
applied x _ = x

oversaturated :: forall a. a -> Array (Identity Ignore a) -> a
oversaturated x _ = x

preserved :: forall a. a -> Array (Identity a) -> a
preserved x _ = x

testDirect x = direct x x
testApplied x = applied x x
testOversaturated x = oversaturated x x
testCycle x = preserved x x
