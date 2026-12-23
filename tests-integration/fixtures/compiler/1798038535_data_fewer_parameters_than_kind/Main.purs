module Main where

type UnaryKind = Type -> Type

data Exact :: UnaryKind
data Exact a = Exact a

data Late :: Type -> forall k. k -> Type
data Late a b = Late a

data None :: Type -> Type
data None

data Fewer :: Type -> Type -> Type
data Fewer a = Fewer a

newtype FewerNewtype :: Type -> Type -> Type
newtype FewerNewtype a = FewerNewtype a

data FewerKindSynonym :: Type -> UnaryKind
data FewerKindSynonym a

data FewerLate :: Type -> forall k. k -> Type
data FewerLate a = FewerLate a
