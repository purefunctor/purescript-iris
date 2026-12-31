-- @inline Methods.checkInt.check arity=1
-- @inline Methods.checkInt.bump always
-- @inline Methods.checkInt.hidden always
-- @inline Methods.checkInt.external always
-- @inline Methods.ordinaryAlias always
-- @inline Methods.withOps always
module Main where

import Prelude

import Methods as Methods
import Other as Other

direct :: Int -> Int
direct x = Methods.inspectAlias x

local :: Int -> Int
local = Methods.inspectAlias

detached :: Int -> Int
detached x = local x

increment :: Int -> Int
increment x = Methods.incrementAlias x

hidden :: Int -> Int
hidden x = Methods.hiddenAlias x

external :: Int -> Int
external x = Methods.externalAlias x

ordinary :: Int -> Int
ordinary x = Methods.ordinaryAlias x

alias :: Int -> Int
alias = Methods.inspect

caseArgument :: Int -> Int
caseArgument x = alias (case x of
  0 -> 1
  _ -> x + 2)

step :: Int -> Int
step n = n * 3

named :: Int -> Int
named n = Methods.withOps { step } n

imported :: Int -> Int
imported n = Methods.withOps { step: Methods.increment } n

foreignStep :: Int -> Int
foreignStep n = Methods.withOps { step: Other.inspect } n

ops :: { step :: Int -> Int }
ops = { step: Other.inspect }

selected :: Int -> Int
selected n = Methods.select ops n

passed :: Int -> Int
passed n = Methods.pass ops.step n

passedImport :: Int -> Int
passedImport n = Methods.pass Methods.inspect n

selectedFrom :: { step :: Int -> Int } -> Int -> Int
selectedFrom record n = Methods.select record n
