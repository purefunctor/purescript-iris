module Main where

import Safe.Coerce (coerce)

newtype Age = Age Int

data Proxy :: forall k. k -> Type
data Proxy a = Proxy

data Roles :: Type -> forall k. k -> (k -> Type) -> Type
data Roles a b f = Roles a (f b)

type role Roles representational nominal representational

representational :: Roles Int "label" Proxy -> Roles Age "label" Proxy
representational = coerce

nominal :: Roles Int "label" Proxy -> Roles Int "other" Proxy
nominal = coerce
