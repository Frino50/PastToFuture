package Game.Other
{
   import com.kongregate.as3.client.KongregateAPI;
   import com.kongregate.as3.client.events.KongregateEvent;
   
   public class KongAPI
   {
      
      private var stageRoot:*;
      
      private var kongregate:KongregateAPI;
      
      private var kongregateServiceLoaded:Boolean = false;
      
      public function KongAPI(param1:*)
      {
         super();
         this.stageRoot = param1;
      }
      
      public function initKongregateAPI() : *
      {
         this.kongregate = new KongregateAPI();
         this.stageRoot.addChild(this.kongregate);
         this.kongregate.addEventListener(KongregateEvent.COMPLETE,this.serviceLoaded);
      }
      
      private function serviceLoaded(param1:KongregateEvent) : void
      {
         this.kongregate.services.connect();
         this.kongregateServiceLoaded = true;
      }
      
      private function isServiceLoaded() : Boolean
      {
         if(Boolean(this.kongregate) && this.kongregateServiceLoaded)
         {
            return true;
         }
         return false;
      }
      
      public function submitData(param1:String = "TEST", param2:int = 0) : *
      {
         if(this.isServiceLoaded())
         {
            this.kongregate.stats.submit(param1,param2);
            trace("submit : " + param1 + "  value : " + String(param2));
         }
      }
   }
}

