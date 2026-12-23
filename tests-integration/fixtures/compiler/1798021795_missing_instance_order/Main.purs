module Main where

class A a where
  a :: a -> Int

class B a where
  b :: a -> Int

class D a where
  d :: a -> Int

data Box a = Box a

data Foo = Foo

instance (A a, B a) => A (Box a) where
  a _ = 0

join :: Int -> Int -> Int
join left _ = left

missing :: Int
missing = join (a (Box Foo)) (join (d Foo) (b Foo))
