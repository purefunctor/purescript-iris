module Main where

data F a b
data G a b

type S0 a b = (x :: Int)
type S1 a b = S0 (F a b) (G a b)
type S2 a b = S1 (F a b) (G a b)
type S3 a b = S2 (F a b) (G a b)
type S4 a b = S3 (F a b) (G a b)
type S5 a b = S4 (F a b) (G a b)
type S6 a b = S5 (F a b) (G a b)
type S7 a b = S6 (F a b) (G a b)
type S8 a b = S7 (F a b) (G a b)
type S9 a b = S8 (F a b) (G a b)
type S10 a b = S9 (F a b) (G a b)
type S11 a b = S10 (F a b) (G a b)
type S12 a b = S11 (F a b) (G a b)
type S13 a b = S12 (F a b) (G a b)
type S14 a b = S13 (F a b) (G a b)
type S15 a b = S14 (F a b) (G a b)
type S16 a b = S15 (F a b) (G a b)
type S17 a b = S16 (F a b) (G a b)
type S18 a b = S17 (F a b) (G a b)
type S19 a b = S18 (F a b) (G a b)
type S20 a b = S19 (F a b) (G a b)
type S21 a b = S20 (F a b) (G a b)
type S22 a b = S21 (F a b) (G a b)
type S23 a b = S22 (F a b) (G a b)
type S24 a b = S23 (F a b) (G a b)
type S25 a b = S24 (F a b) (G a b)
type S26 a b = S25 (F a b) (G a b)
type S27 a b = S26 (F a b) (G a b)
type S28 a b = S27 (F a b) (G a b)
type S29 a b = S28 (F a b) (G a b)
type S30 a b = S29 (F a b) (G a b)

class Determined a (r :: Row Type) | a -> r where
  determined :: a -> { | r } -> Int

instance Determined Int (S30 Int Int) where
  determined value _ = value

class Rejected (r :: Row Type)

instance Rejected (S30 Int Int)

test :: Int
test = determined 1 { x: 1 }
