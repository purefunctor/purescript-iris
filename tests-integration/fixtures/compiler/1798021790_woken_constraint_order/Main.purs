module Main where

class A a where
  a :: a -> Int

class B a where
  b :: a -> Int

class C a where
  c :: a -> Int

class D a where
  d :: a -> Int

class E a where
  e :: a -> Int

class Both t u v | t -> u v

class Trigger t u v where
  trigger :: t -> u -> v -> Int

data Box a = Box a

data Two a b = Two a b

data Tag a b = Tag a b

instance (B a, C b) => A (Two a b) where
  a _ = 0

instance D a => B (Box a) where
  b _ = 0

instance E a => C (Box a) where
  c _ = 0

instance Both (Tag p q) (Box p) (Box q)

instance Both t u v => Trigger t u v where
  trigger _ _ _ = 0

join :: Int -> Int -> Int
join left _ = left

before x y u v = join (a (Two u v)) (trigger (Tag x y) u v)

unrelated0 x y = join (d x) (e y)

unrelated1 x y = join (d x) (e y)

unrelated2 x y = join (d x) (e y)

unrelated3 x y = join (d x) (e y)

unrelated4 x y = join (d x) (e y)

unrelated5 x y = join (d x) (e y)

after x y u v = join (a (Two u v)) (trigger (Tag x y) u v)

helper1 :: forall t u v. Trigger t u v => t -> u -> v -> Int
helper1 = trigger

helper2 :: forall v u t. Trigger t u v => t -> u -> v -> Int
helper2 = trigger

use1 x y u v = join (a (Two u v)) (helper1 (Tag x y) u v)

use2 x y u v = join (a (Two u v)) (helper2 (Tag x y) u v)

flipped x y u v = join (a (Two v u)) (trigger (Tag x y) u v)

lateWoken x y u v = join (b v) (join (a (Two u v)) (join (d x) (join (b u) (trigger (Tag x y) u v))))
