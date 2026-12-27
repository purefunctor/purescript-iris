module Main (direct, partial, escaped, records, capture, forwarded) where

import Library (pair)
import Prim.Row (class Lacks)

direct :: Int -> Int -> Array Int
direct a b = pair a b

partial :: Int -> Int -> Array Int
partial a = pair a

escaped :: Int -> Int -> Array Int
escaped = pair

wrap :: forall r. Lacks "x" r => Lacks "y" r => (Int -> Int) -> Int -> Record r -> { n :: Int, r :: Record r }
wrap f n r = { n: f n, r }

records :: (Int -> Int) -> Array { n :: Int, r :: { z :: Int } }
records f = [ wrap f (f 2) { z: f 7 }, wrap f (f 3) { z: f 8 } ]

keep :: forall r. Lacks "x" r => Int -> Record r -> { n :: Int, r :: Record r }
keep n r = { n, r }

capture :: Int -> { y :: Int } -> { n :: Int, r :: { y :: Int } }
capture n = keep n

loop :: forall r. Lacks "x" r => Boolean -> Record r -> Record r
loop true r = loop false r
loop false r = r

forward :: forall r. Lacks "x" r => Int -> Record r -> { n :: Int, r :: Record r }
forward n r = { n, r: loop true r }

forwarded :: Int -> { n :: Int, r :: { z :: Int } }
forwarded n = forward n { z: n }
