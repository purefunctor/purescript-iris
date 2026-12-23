module Main where

data Proxy :: forall k. k -> Type
data Proxy a = Proxy

data Pair :: forall j. j -> forall k. (j -> k) -> Type
data Pair a b = Pair

foreign import data Both :: forall j. j -> forall k. k -> Type

type Ignore :: Type -> forall k. k -> Type
type Ignore a = Proxy

type PairWith :: forall j. j -> forall k. (j -> k) -> Type
type PairWith a = Pair a

type PairAlias :: forall j. j -> forall k. (j -> k) -> Type
type PairAlias = Pair

type IgnoreBoth :: Type -> forall j. j -> forall k. k -> Type
type IgnoreBoth a = Both

ignoreSymbol :: Ignore Int "x"
ignoreSymbol = Proxy :: Proxy "x"

ignoreConstructor :: Ignore Int Array
ignoreConstructor = Proxy :: Proxy Array

pairWith :: Pair Int Array -> PairWith Int Array
pairWith pair = pair

pairAlias :: Pair Int Array -> PairAlias Int Array
pairAlias pair = pair

ignoreBoth :: IgnoreBoth Int "x" Array -> Both "x" Array
ignoreBoth both = both
