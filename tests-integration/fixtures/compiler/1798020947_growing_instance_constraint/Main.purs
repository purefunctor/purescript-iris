module Main where

class First a where
  first :: a -> Int

class Second a where
  second :: a -> Int

data T a = T

instance Second (T a) => First (T a) where
  first _ = 0

instance First (T (T a)) => Second (T a) where
  second _ = 0

test :: Int
test = first (T :: T Int)

wide :: Int
wide =
  first
    ( T
        :: T
             { a :: Int
             , b :: Int
             , c :: Int
             , d :: Int
             , e :: Int
             , f :: Int
             , g :: Int
             , h :: Int
             , i :: Int
             , j :: Int
             , k :: Int
             , l :: Int
             , m :: Int
             , n :: Int
             , o :: Int
             , p :: Int
             , q :: Int
             , r :: Int
             , s :: Int
             , t :: Int
             }
    )
