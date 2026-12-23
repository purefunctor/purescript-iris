module Main where

import Prim.Row (class Cons, class Union)

data P (r :: Row Type) = P

class C (r :: Row Type)

need :: forall r. C r => P r -> Int
need _ = 0

consHasExtraFields :: forall r. Cons "x" Int r (x :: Int, y :: String) => C (y :: String) => P r -> Int
consHasExtraFields p = need p

consMissingExtraFields :: forall r. Cons "x" Int r (x :: Int, y :: String) => C () => P r -> Int
consMissingExtraFields p = need p

unionHasExtraFields :: forall r. Union (x :: Int) r (x :: Int, y :: String) => C (y :: String) => P r -> Int
unionHasExtraFields p = need p

unionMissingExtraFields :: forall r. Union (x :: Int) r (x :: Int, y :: String) => C () => P r -> Int
unionMissingExtraFields p = need p
