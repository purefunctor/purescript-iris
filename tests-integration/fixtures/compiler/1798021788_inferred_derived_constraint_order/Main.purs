module Main where

class A a where
  a :: a -> Int

class B a where
  b :: a -> Int

class C a where
  c :: a -> Int

class D a where
  d :: a -> Int

data Box a = Box a

data Two a b = Two a b

instance (A a, B a) => A (Box a) where
  a _ = 0

instance (A a, C b) => A (Two a b) where
  a _ = 0

join :: Int -> Int -> Int
join left _ = left

derived x y = join (a (Box x)) (join (c y) (d x))

repeated x y = join (c y) (join (a (Box x)) (join (b x) (c y)))

nested x y = a (Two (Box x) y)

merged x y = join (a (Box x)) (join (c y) (b x))
