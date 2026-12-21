module Main where

import Iris.StyleX as StyleX

base = StyleX.create { root: { color: "red" } }

styles = StyleX.create { root: { color: StyleX.className base.root } }
