module Main where

foreign import data Proxy :: forall k. k -> Type
foreign import data Same :: forall k. k -> k -> Type

type StopsBefore :: Type -> Type -> forall k. k -> Type
type StopsBefore a b = Proxy

type BindsAll :: Type -> forall k. k -> Type
type BindsAll a b = a

type BindsSome :: Type -> forall k. k -> k -> Type
type BindsSome a b = Same b

type BindsAfterLeading :: forall j. j -> forall k. k -> Type
type BindsAfterLeading a b = Proxy a

type BindsTooMany :: Type -> forall k. k -> Type
type BindsTooMany a b c = a

type BindsBetween :: Type -> forall j. j -> forall k. k -> Type
type BindsBetween a b = Proxy

type LateKind = Type -> forall k. k -> Type

type BindsKindSynonym :: LateKind
type BindsKindSynonym a b = a
