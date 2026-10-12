package
{
   import Game.System.GameObject.Character.Succubus;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol1360")]
   public dynamic class succubus_mc extends Succubus
   {
      
      public function succubus_mc()
      {
         super();
         addFrameScript(36,this.frame37,56,this.frame57,109,this.frame110,129,this.frame130,140,this.frame141,150,this.frame151,169,this.frame170,224,this.frame225);
      }
      
      internal function frame37() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame57() : *
      {
         gotoAndPlay("move");
      }
      
      internal function frame110() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame130() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame141() : *
      {
         gotoAndPlay("hit_stun");
      }
      
      internal function frame151() : *
      {
         gotoAndPlay("fly");
      }
      
      internal function frame170() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame225() : *
      {
         stop();
      }
   }
}

