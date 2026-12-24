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
m1 x s = const (aa s x) (\_ -> r0000 0)

class Next a b | a -> b where next :: a -> b
data T0 = T0
data T1 = T1
data T2 = T2
data T3 = T3
data T4 = T4
data T5 = T5
instance Next T0 T1 where next _ = T1
instance Next T1 T2 where next _ = T2
instance Next T2 T3 where next _ = T3
instance Next T3 T4 where next _ = T4
instance Next T4 T5 where next _ = T5

r0000 k = r0001 (next T0)
r0001 x = r0002 (next x)
r0002 x = r0003 (next x)
r0003 x = r0004 (next x)
r0004 x = const (const 0 (next x)) (\_ -> aa)
