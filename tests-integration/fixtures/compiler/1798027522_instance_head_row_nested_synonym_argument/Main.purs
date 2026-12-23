module Main where

data Tagged :: forall k. k -> Type -> Type
data Tagged a b = Tagged

type First :: Type -> Type -> Type
type First a b = a

type Drop (a :: Type) = First Type (Tagged (A Int) (B Int))

data D (a :: Drop (A Int)) = D

type A (t :: Type) = Tagged D t

type B (t :: Type) = Tagged D (A t)

class C a where
  c :: a -> Int

instance C (A (A { x :: Int })) where
  c _ = 0

instance C (A (B { y :: Int })) where
  c _ = 1

test :: A (A { x :: Int }) -> Int
test value = c value
