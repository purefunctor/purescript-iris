module Main where

class A a where
  a :: a -> Int

class B a where
  b :: a -> Int

class C a where
  c :: a -> Int

class D a where
  d :: a -> Int

join :: Int -> Int -> Int
join left _ = left

foreign import make :: forall a. Int -> a

ambiguous = join (a (make 1)) (join (b (make 2)) (join (c (make 3)) (d (make 4))))
