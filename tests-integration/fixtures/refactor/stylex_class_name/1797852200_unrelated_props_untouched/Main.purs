module Main where

import Iris.StyleX as StyleX

styles = StyleX.create { root: { color: "red" } }

props :: String -> { className :: String }
props className = { className }

local :: String
local = (props "card").className

record :: String
record = (StyleX.recordProps styles).root.className
