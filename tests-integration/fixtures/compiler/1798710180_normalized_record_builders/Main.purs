-- @inline Override.withLiteral arity=2
module Main where

import Prelude

import Library as Library
import Override as Override
import Record as Record
import Record.Builder (build, buildFromScratch, merge, modify)

adjust :: (Int -> Int) -> { x :: Int } -> { x :: Int, y :: Int }
adjust f = build (Library.adjust f)

capture :: { x :: Int } -> { x :: Unit -> Int, y :: Int }
capture = build (Library.adjust (\x _ -> x))

direct :: (Int -> Int) -> Int
direct f = (build (Library.handler f) { x: 11 }).run 4

detached :: (Int -> Int) -> Int
detached f = let run = (build (Library.handler f) { x: 11 }).run in run 4

options :: Int -> { port :: Int, secure :: Boolean }
options n = Record.merge (buildFromScratch (Library.options n)) { port: 80, secure: true }

overridden :: Int -> { port :: Int }
overridden = Override.options

literalTotal :: Int -> Int
literalTotal n = Override.withLiteral (\r -> r.x + r.y) n

sourceTotal :: { x :: Int } -> Int
sourceTotal source = Override.withSource (\r -> r.x + r.y) source

reshape :: Int -> { y :: Int }
reshape n = build (Library.reshape n) { x: 3 }

reshapeUnknown :: Int -> { x :: Int } -> { y :: Int }
reshapeUnknown n = build (Library.reshape n)

overwrite :: (Int -> Int) -> (Int -> Int) -> { x :: Int, y :: Int }
overwrite f g = build (Library.adjust (f <<< g) >>> merge { x: 9 }) { x: 4 }

overwriteTwice :: (Int -> Int) -> Int -> { x :: Int }
overwriteTwice f n = Library.replace (f <<< f) n

overwriteInput :: (Int -> Int) -> Int -> { x :: Int }
overwriteInput f n =
  let x = (f <$> f) n
  in Library.replace identity x

discardHooks :: (Int -> Int) -> Int -> Int -> { port :: Int, count :: Int }
discardHooks f n =
  let
    x = (f <$> f) n
    hooks = [ \q -> x + q ]
  in \port ->
    let c = Library.config hooks port
    in { port: c.port + 1, count: 0 }

discardRecursive :: (Int -> Int) -> Int -> Int -> { port :: Int, count :: Int }
discardRecursive f n =
  let
    x = (f <$> f) n
    hook 0 = x
    hook q = hook (q - 1)
  in \port ->
    let c = Library.config [ hook ] port
    in { port: c.port + 1, count: 0 }

initial :: Int
initial = ((_ + 1) <$> (_ * 3)) 5

initialHooks :: Array (Int -> Int)
initialHooks = [ \q -> initial + q ]

discardGlobal :: Int -> { port :: Int, count :: Int }
discardGlobal port =
  let c = Library.config initialHooks port
  in { port: c.port + 1, count: 0 }

hook :: Int -> Int
hook q = initial + q

discardNamed :: Int -> Int
discardNamed port = (Library.config [ hook ] port).port

discardImported :: Int -> Int
discardImported port = (Library.configured port).port

class Hook a where
  runHook :: a -> a

instance Hook Int where
  runHook q = initial + q

discardMethod :: Int -> Int
discardMethod port = (Library.config [ runHook ] port).port

class Default a where
  defaultValue :: a

instance Default Int where
  defaultValue = ((_ + 1) <$> (_ * 3)) 7

discardDefault :: Int -> Int
discardDefault port = (Library.config [ \q -> q + defaultValue ] port).port

beside :: (Int -> Int) -> (Int -> Int -> Int) -> Int -> Int
beside f make n =
  let r = { run: make n, x: f n }
  in r.run 3 + (build (Library.adjust f) { x: n }).x

ordered :: (Int -> Int -> Int) -> (Int -> { x :: Int }) -> { x :: Int, y :: Int }
ordered make source = build
  (modify Library.y (make 1) <<< Library.adjust (make 2))
  (source 3)
