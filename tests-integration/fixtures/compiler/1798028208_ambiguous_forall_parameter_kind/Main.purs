module Main where

data Proxy a = Proxy

type Const a b = a

data Ambiguous (a :: forall z. Type) = Ambiguous

data AmbiguousAnnotated (a :: forall (z :: Type). Type) = AmbiguousAnnotated

data AmbiguousNested (a :: (forall z. Type) -> Type) = AmbiguousNested

data AmbiguousErased (a :: forall (z :: Type). Proxy (Const Type z) -> Type) = AmbiguousErased

data Determined (a :: forall z. Proxy z -> Type) = Determined

data DeterminedByResult (a :: forall k. Type -> Proxy k) = DeterminedByResult

data DeterminedSecond (a :: Type) (b :: forall z. Proxy z -> Type) = DeterminedSecond a

data WithoutConstructors (a :: forall z. Type)

data WithSignature :: (forall z. Type) -> Type
data WithSignature a = WithSignature
