package
{
   import Game.System.GameObject.Spell.SpellTornado;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol4978")]
   public dynamic class spell_tornado_mc extends SpellTornado
   {
      
      public function spell_tornado_mc()
      {
         super();
         addFrameScript(35,this.frame36,47,this.frame48);
      }
      
      internal function frame36() : *
      {
         gotoAndPlay(29);
      }
      
      internal function frame48() : *
      {
         stop();
      }
   }
}

