module Main where

import Prelude

data Two a b = Two a b

class P a b | a -> b where p :: a -> b
instance P a b => P (Two a c) (Two b b) where p (Two a _) = Two (p a) (p a)

class Q a b | a -> b where q :: a -> b
instance Q a b => Q (Two a a) (Two (Two b b) (Two b b)) where
  q (Two a _) = Two (Two (q a) (q a)) (Two (q a) (q a))

same :: forall a. a -> a -> a
same a _ = a

seed :: forall a. Two a a -> Int
seed _ = 0

aa n x = bb n x (p x)
bb n x y = m1 (same x (q y)) (seed x)
m1 x s = m2 x s
m2 x s = m3 x s
m3 x s = m4 x s
m4 x s = aa s x
