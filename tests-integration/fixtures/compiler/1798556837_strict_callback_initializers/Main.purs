module Main where

import Prelude

import Data.Function.Uncurried (Fn2, runFn2)

initialize :: ((Unit -> Int) -> Int) -> { call :: Fn2 Int Int Int } -> Int
initialize force r =
  let
    read :: Unit -> Int
    read _ = (let unused = result in runFn2 r.call) 5 2
    result = force (\_ -> read unit)
  in result

newtype Handler = Handler { call :: Int -> Int -> Int }

unwrap :: Handler -> { call :: Int -> Int -> Int }
unwrap (Handler r) = r

invoke :: Semiring Int => Handler -> Int
invoke handler = (\k -> k) (let unused = (add :: Int -> Int -> Int) in (unwrap handler).call) 5 2
