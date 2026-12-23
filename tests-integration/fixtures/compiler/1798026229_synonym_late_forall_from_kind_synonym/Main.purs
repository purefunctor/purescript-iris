module Main where

data Proxy :: forall k. k -> Type
data Proxy a = Proxy

type Polymorphic = forall k. k -> Type

type IgnoreKind = Type -> Polymorphic

type IgnoreResult :: Type -> Polymorphic
type IgnoreResult a = Proxy

type IgnoreWhole :: IgnoreKind
type IgnoreWhole a = Proxy

ignoreResult :: IgnoreResult Int "x"
ignoreResult = Proxy :: Proxy "x"

ignoreWhole :: IgnoreWhole Int Array
ignoreWhole = Proxy :: Proxy Array
