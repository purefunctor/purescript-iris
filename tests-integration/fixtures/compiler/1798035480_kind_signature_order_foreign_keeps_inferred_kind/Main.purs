module Main where

data Proxy :: forall k. k -> Type
data Proxy a = Proxy

data Pair a b = Pair a b

foreign import data ForeignData :: Data Int -> Type

data Data :: Type -> Type
data Data a = Data (Inferred Int) (Proxy Inferred)

data Inferred a = Inferred (forall x. ForeignData x)

foreign import data ForeignSynonym :: Uses Int -> Type

data Uses :: Type -> Type
data Uses a = Uses (Synonym Int) (forall x. Synonym x) (forall (x :: Uses Int). ForeignSynonym x)

type Synonym a = Pair (Proxy a) (Uses Int)
