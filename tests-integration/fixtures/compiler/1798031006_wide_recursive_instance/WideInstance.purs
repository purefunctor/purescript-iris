module WideInstance where

class C a where
  c :: a -> Int

data T :: Type -> Type
data T a = T

instance
  ( C (T a)
  , C (T a)
  , C (T a)
  , C (T a)
  , C (T a)
  , C (T a)
  , C (T a)
  , C (T a)
  , C (T a)
  , C (T a)
  ) =>
  C (T a) where
  c _ = 0

test :: Int
test = c (T :: T Int)
