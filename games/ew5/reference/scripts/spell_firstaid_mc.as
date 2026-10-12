package
{
   import Game.System.GameObject.Spell.SpellFirstAid;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol4712")]
   public dynamic class spell_firstaid_mc extends SpellFirstAid
   {
      
      public function spell_firstaid_mc()
      {
         super();
         addFrameScript(55,this.frame56);
      }
      
      internal function frame56() : *
      {
         stop();
      }
   }
}

