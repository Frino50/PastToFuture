package Game.System.GameObject.Character
{
   import flash.display.MovieClip;
   import flash.events.Event;
   
   public class Hobbit extends CharacterBase
   {
      
      public var boxHit:MovieClip;
      
      public var boxBody:MovieClip;
      
      public function Hobbit()
      {
         super();
      }
      
      public function destroy() : *
      {
         this.removeEventListener(Event.ENTER_FRAME,this.frameHandle);
         remove();
      }
      
      public function init(param1:*, param2:*, param3:*, param4:int = 0, param5:String = "unit", param6:String = "ally") : *
      {
         setup(this,param1,param2,param3,param4,param5,param6);
         this.addEventListener(Event.ENTER_FRAME,this.frameHandle,false,0,true);
      }
      
      private function frameHandle(param1:Event) : void
      {
         if(isPaused() == false)
         {
            if(this.currentFrame == 77)
            {
               if(setHitTest(this,this.boxHit,3,1,"stun",0.5,2,0))
               {
                  if(isFaceLeft())
                  {
                     mGF.effectMgr.crushEffect(clip.x - 50,clip.y - 30,1,-1);
                  }
                  else
                  {
                     mGF.effectMgr.crushEffect(clip.x + 50,clip.y - 30,1,1);
                  }
                  mGF.soundMgr.playSoundEffect("hit_strike",0.3);
               }
            }
            update();
         }
         if(isEnableDestroy())
         {
            this.destroy();
         }
      }
   }
}

