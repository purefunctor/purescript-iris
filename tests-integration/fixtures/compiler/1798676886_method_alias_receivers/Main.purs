-- @inline Methods.checkInt.check arity=1
-- @inline Methods.checkInt.bump always
module Main where

import Methods as Methods

direct :: Int -> Int
direct x = Methods.inspectAlias x

local :: Int -> Int
local = Methods.inspectAlias

detached :: Int -> Int
detached x = local x

increment :: Int -> Int
increment x = Methods.incrementAlias x
