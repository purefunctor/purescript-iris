module Main where

data Tagged :: forall k. k -> Row Type -> Type
data Tagged a r = Tagged

type First :: Type -> Type -> Type
type First a b = a

type Drop (a :: Type) = First Type A

data D (a :: Drop A) = D

type A = Tagged D (x :: Int)

class C a

instance C A
