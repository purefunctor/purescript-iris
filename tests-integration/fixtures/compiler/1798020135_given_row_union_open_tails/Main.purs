module Main where

import Prim.Row (class Union)

data P (r :: Row Type) = P

class C (r :: Row Type)

need :: forall r. C r => P r -> Int
need _ = 0

rightHasExtraFields :: forall r t. Union (x :: Int) r (x :: Int, y :: String | t) => C (y :: String | t) => P r -> Int
rightHasExtraFields p = need p

rightMissingExtraFields :: forall r t. Union (x :: Int) r (x :: Int, y :: String | t) => C t => P (y :: String | r) -> Int
rightMissingExtraFields p = need p

unionHasExtraFields :: forall r t. Union (x :: Int) (y :: String | r) (x :: Int | t) => C (y :: String | r) => P t -> Int
unionHasExtraFields p = need p

unionMissingExtraFields :: forall r t. Union (x :: Int) (y :: String | r) (x :: Int | t) => C r => P (y :: String | t) -> Int
unionMissingExtraFields p = need p
