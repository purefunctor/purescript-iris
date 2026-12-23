module Main where

data Proxy :: forall k. k -> Type
data Proxy a = Proxy

type Ignore :: Type -> forall k. k -> Type
type Ignore a = Proxy

type NotPolymorphic :: Type -> forall k. k -> Type
type NotPolymorphic a = Array

wrongArgument :: Ignore Int "x"
wrongArgument = Proxy :: Proxy "y"
