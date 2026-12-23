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

before x y = join (a x) (join (b y) (join (c x) (d y)))

unrelated0 x y = join (a x) (b y)

unrelated1 x y = join (a x) (b y)

unrelated2 x y = join (a x) (b y)

unrelated3 x y = join (a x) (b y)

unrelated4 x y = join (a x) (b y)

unrelated5 x y = join (a x) (b y)

unrelated6 x y = join (a x) (b y)

after x y = join (a x) (join (b y) (join (c x) (d y)))
