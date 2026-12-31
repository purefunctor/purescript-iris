-- @inline Receiver.checked always
-- @inline Receiver.inspectAlias always
-- @inline Receiver.viaAlias always
-- @inline Receiver.viaPartial always
-- @inline Receiver.invoke always
-- @inline Receiver.composeWith always
-- @inline Receiver.addLimit always
module Main where

import Prelude

import Receiver as Receiver

checked :: Int -> Int
checked x = Receiver.checked x

directAlias :: Int -> Int
directAlias x = Receiver.inspectAlias x

repeated :: Int -> Int
repeated x = Receiver.checked (Receiver.checked x)

viaAlias :: Int -> Int
viaAlias x = Receiver.viaAlias x

viaPartial :: Int -> Int
viaPartial x = Receiver.viaPartial x

callback :: Int -> Int
callback x = Receiver.invoke Receiver.inspect x

nested :: Int -> Int
nested x = Receiver.inspect (Receiver.invoke Receiver.inspect x)

uncurried :: Int -> Int
uncurried x = Receiver.invoke2 Receiver.difference (let n = Receiver.inspect x in n + n) 3

run :: (Int -> Int) -> Int -> Int
run f x = f x

composed :: Int -> Int
composed x = run (Receiver.composeWith (\n -> n + 1)) x

addLimit :: Int -> Int
addLimit x = Receiver.addLimit x
