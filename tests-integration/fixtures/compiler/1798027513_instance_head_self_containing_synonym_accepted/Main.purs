module Main where

data Proxy :: forall k. k -> Type
data Proxy a = Proxy

type First :: Type -> Type -> Type
type First a b = a

type Labelled = (x :: Int)

type Drop (a :: Type) = First Type (A ())

data D (a :: Drop (A ())) = D

type A (r :: Row Type) = Proxy D

data Pair a b = Pair a b

class C a where
  c :: a -> Int

instance C (A Labelled) where
  c _ = 0

instance C (Pair (A ()) (A Labelled)) where
  c _ = 1

test :: A () -> Int
test value = c value
