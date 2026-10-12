package
{
   import Game.System.GameObject.Character.Tank;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol2614")]
   public dynamic class tank_mc extends Tank
   {
      
      public function tank_mc()
      {
         super();
         addFrameScript(32,this.frame33,56,this.frame57,104,this.frame105,124,this.frame125,135,this.frame136,145,this.frame146,160,this.frame161,199,this.frame200);
      }
      
      internal function frame33() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame57() : *
      {
         gotoAndPlay("move");
      }
      
      internal function frame105() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame125() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame136() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame146() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame161() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame200() : *
      {
         stop();
      }
   }
}

