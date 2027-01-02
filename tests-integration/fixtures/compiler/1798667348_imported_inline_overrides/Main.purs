-- @inline Control.again arity=1
-- @inline Math.Tools.increment never
-- @inline Math.Tools.double always
-- @inline Math.Tools.render arity=3
-- @inline Math.Tools.combine always
module Main where

import Control as Control
import Math.Tools as Tools

step :: Int -> Int
step x = Tools.double (Tools.increment x)

control :: Int -> Int
control = Control.step

aliased :: Int -> Int
aliased x = Control.again (Control.twice x)

partial :: Int -> String -> String
partial x = Tools.render x

other :: Int -> String -> String
other x = Tools.render (step x)

third :: Int -> String -> String
third x = Tools.render (control x)

full :: Int -> String -> String
full x suffix = Tools.render x suffix

shared :: (Int -> Int) -> Boolean -> Boolean -> Int
shared f c d = Tools.combine f c d
