module Main where

import Prelude

import Control.Monad.Cont (cont, runCont)
import Data.Function.Uncurried (Fn2, runFn2)

nested :: Int -> Int
nested n = runCont (do
  a <- cont \k -> k (n + 1)
  b <- cont \k -> k (a * 3)
  pure (a + b)) identity

twice :: Int -> Int
twice n = runCont (do
  a <- cont \k -> k n + k (n + 2)
  pure (a * 3)) identity

observe :: (Int -> Int) -> Int
observe f = runCont (do
  a <- cont \k -> k (f 7)
  b <- cont \k -> k 2 + k 5
  pure (a + f b)) identity

skip :: (Int -> Int) -> Int
skip f = runCont (do
  _ <- cont \_ -> 42
  pure (f 0)) identity

contains :: { has :: Int -> Boolean } -> (Int -> Int) -> Boolean
contains s f = s.has (runCont (do
  a <- cont \k -> k (f 1)
  pure (a * a)) identity)

send :: { emit :: Fn2 Int Int Int } -> (Int -> Int) -> Int
send r f = runFn2 r.emit (f 2) (runCont (do
  a <- cont \k -> k (f 3)
  pure (a + a)) identity)
