module Main where

data T :: Type -> Type
data T a = T

class First a where
  first :: a -> Int

class Second a

instance Second (T a) => First (T a) where
  first _ = 0

instance First (T (T a)) => Second (T a)

type Three a = T (T (T a))

type Twelve a = Three (Three (Three (Three a)))

endless :: Int
endless = first (T :: T Int)

cutByGiven :: First (Twelve Int) => Int
cutByGiven = first (T :: T Int)

endlessAgain :: Int
endlessAgain = first (T :: T Int)
