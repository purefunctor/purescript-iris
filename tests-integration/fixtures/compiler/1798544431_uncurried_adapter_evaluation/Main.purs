-- @inline Main.parser always
-- @inline Main.parse always
module Main where

import Prelude

import Data.Function.Uncurried (Fn2, Fn3, mkFn2, mkFn3, runFn2, runFn3)

invoke :: (Int -> Int -> Int) -> (Int -> Int) -> Int
invoke f input = runFn2 (mkFn2 (runFn2 (mkFn2 (runFn2 (mkFn2 f))))) (input 3) (input 7)

partial :: Fn2 Int Int Int -> (Int -> Int) -> Int -> Int
partial f input = runFn2 (mkFn2 (runFn2 f)) (input 4)

applyField :: { call :: Int -> Int -> Int } -> Int
applyField r = runFn2 (mkFn2 r.call) 5 2

applyArgument :: { call :: Int -> Int -> Int } -> Int
applyArgument r = (\callback -> runFn2 (mkFn2 callback) 5 2) r.call

applyLocal :: (Int -> { call :: Int -> Int -> Int }) -> Int
applyLocal make =
  let callback = (make 4).call
  in runFn2 (mkFn2 callback) 5 2

applyCaptured :: (Int -> { call :: Int -> Int -> Int }) -> Int
applyCaptured make =
  let callback = (make 4).call
  in runFn2 (mkFn2 \x -> callback x) 5 2

applyInside :: (Int -> { call :: Int -> Int -> Int }) -> Int
applyInside make = runFn2 (mkFn2 \x -> let callback = (make 4).call in callback x) 5 2

applyNested :: (Int -> { call :: Int -> Int -> Int }) -> Int
applyNested make =
  let callback = (make 4).call
  in runFn2 (mkFn2 (runFn2 (mkFn2 \x y -> callback x y))) 5 2

applyAfterDiscard :: { call :: Int -> Int -> Int } -> Int
applyAfterDiscard r =
  (\callback -> let unused = runFn2 (mkFn2 callback) in callback) r.call 5 2

applyAfterCapture :: { call :: Int -> Int -> Int } -> Int
applyAfterCapture r =
  (\callback -> let unused = runFn2 (mkFn2 \x y -> callback x y) in callback) r.call 5 2

applyComputed :: (Int -> Int -> Int) -> (Int -> Int) -> { call :: Fn2 Int Int Int } -> Int
applyComputed f input r =
  let first = input 1
  in runFn2 (mkFn2 f) first (runFn2 (let unused = mkFn2 f in r.call) 6 2)

applyProjected :: (Int -> Int -> Int) -> { call :: Fn2 Int Int Int } -> Int
applyProjected f r =
  let result = runFn2 (let unused = { call: r.call }.call in r.call) 5 2
  in runFn2 (mkFn2 f) result 7

applyAdapted :: { call :: Fn2 Int Int Int } -> Int
applyAdapted r =
  let callback = runFn2 r.call
  in runFn2 (mkFn2 callback) 5 2

applyPartial :: { call :: Fn2 Int Int Int } -> Int
applyPartial r = runFn2 (mkFn2 \x -> runFn2 r.call x) 5 2

applyReturned :: (Int -> Int -> Int) -> { call :: Fn2 Int Int Int } -> Int
applyReturned f r = (let unused = runFn2 (mkFn2 f) 1 2 in runFn2 r.call) 5 2

applyAlias :: (Int -> Int -> Int) -> { call :: Fn2 Int Int Int } -> Int
applyAlias f r =
  (let unused = runFn2 (mkFn2 f) 1 2 in let callback = r.call in runFn2 callback) 5 2

newtype Parser a = Parser (forall r. Fn3 Int (Fn2 Int a r) (Int -> r) r)

parser :: forall a. (forall r. Int -> (Int -> a -> r) -> (Int -> r) -> r) -> Parser a
parser action = Parser (mkFn3 \pos ok err -> action pos (runFn2 ok) err)

parse :: forall a r. Parser a -> Int -> (Int -> a -> r) -> (Int -> r) -> r
parse (Parser action) pos ok err = runFn3 action pos (mkFn2 ok) err

orElse :: forall a. Parser a -> Parser a -> Parser a
orElse first second = parser \pos ok err ->
  parse first pos ok (\_ -> parse second pos ok err)
