module Main where

import Safe.Coerce (coerce)

data Proxy :: forall k. k -> Type
data Proxy a = Proxy

data Wrap a = Wrap a

type role Wrap representational

coerceAppliedFunction :: Wrap (forall a. (->) a a) -> Wrap (forall b. b -> b)
coerceAppliedFunction x = coerce x

coerceOpenKind :: Wrap (forall a. Proxy a) -> Wrap (forall b. Proxy b)
coerceOpenKind x = coerce x

type Identity = forall a. a -> a

newtype Left = Left Identity

newtype Right = Right Identity

coerceBetweenNewtypes :: Left -> Right
coerceBetweenNewtypes x = coerce x

coerceDifferentKinds :: Wrap (forall (a :: Type -> Type). Proxy a) -> Wrap (forall (b :: Type). Proxy b)
coerceDifferentKinds x = coerce x
