module Main where

data Proxy a = Proxy

data Ambiguous (a :: forall z. Type) = Ambiguous

data AmbiguousAnnotated (a :: forall (z :: Type). Type) = AmbiguousAnnotated

data AmbiguousNested (a :: (forall z. Type) -> Type) = AmbiguousNested

data Determined (a :: forall z. Proxy z -> Type) = Determined

data WithoutConstructors (a :: forall z. Type)

data WithSignature :: (forall z. Type) -> Type
data WithSignature a = WithSignature
